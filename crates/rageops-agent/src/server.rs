use crate::artifacts;
use crate::config::AgentConfig;
use crate::lifecycle::{ControlAction, execute_control, read_logs, spawn_log_stream};
use crate::metrics::{collect_status, status_to_telemetry};
use crate::rcon;
use crate::telemetry;
use anyhow::Result;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures_util::stream::{self, Stream};
use reqwest::Client;
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tower_http::trace::TraceLayer;
use tracing::info;

#[derive(Clone)]
pub struct AgentState {
    pub cfg: AgentConfig,
    pub client: Client,
    pub latest_radar_build: Arc<RwLock<Option<String>>>,
    pub started_at: chrono::DateTime<Utc>,
}

#[derive(Deserialize)]
struct LogsQuery {
    n: Option<usize>,
}

#[derive(Deserialize)]
struct CommandBody {
    command: String,
}

#[derive(Deserialize)]
struct SwitchBody {
    build: String,
    #[serde(default = "default_true")]
    restart: bool,
    #[serde(default = "default_true")]
    auto_rollback: bool,
}

#[derive(Deserialize)]
struct InstallBody {
    build: String,
    url: String,
    #[serde(default = "default_true")]
    restart: bool,
    #[serde(default = "default_true")]
    auto_rollback: bool,
}

fn default_true() -> bool {
    true
}

pub fn build_router(state: AgentState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/status", get(status_handler))
        .route("/logs", get(logs_handler))
        .route("/logs/stream", get(logs_stream_handler))
        .route("/control/{action}", post(control_handler))
        .route("/command", post(command_handler))
        .route("/artifacts", get(artifacts_list_handler))
        .route("/artifacts/switch", post(artifacts_switch_handler))
        .route("/artifacts/install", post(artifacts_install_handler))
        .route("/artifacts/rollback", post(artifacts_rollback_handler))
        .route("/metrics", get(metrics_handler))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub async fn run_daemon(cfg: AgentConfig) -> Result<()> {
    let client = Client::builder()
        .user_agent("rageops-agent/0.1 (+https://github.com/soydex/rageops)")
        .timeout(Duration::from_secs(60))
        .build()?;

    let latest_radar_build = Arc::new(RwLock::new(None));
    let sync_handle =
        telemetry::spawn_radar_sync(cfg.clone(), client.clone(), latest_radar_build.clone());

    let state = AgentState {
        cfg: cfg.clone(),
        client,
        latest_radar_build,
        started_at: Utc::now(),
    };
    let app = build_router(state);

    let tcp_handle = if let Some(bind) = &cfg.http_bind {
        let listener = tokio::net::TcpListener::bind(bind).await?;
        info!(bind = %bind, "rageops-agent HTTP listener active");
        let app_clone = app.clone();
        Some(tokio::spawn(async move {
            let _ = axum::serve(listener, app_clone).await;
        }))
    } else {
        None
    };

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        if let Some(parent) = cfg.socket_path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        if cfg.socket_path.exists() {
            let _ = std::fs::remove_file(&cfg.socket_path);
        }

        let listener = tokio::net::UnixListener::bind(&cfg.socket_path)?;
        std::fs::set_permissions(
            &cfg.socket_path,
            std::fs::Permissions::from_mode(cfg.socket_mode),
        )?;
        info!(socket = %cfg.socket_path.display(), "rageops-agent listening");

        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        let _ = std::fs::remove_file(&cfg.socket_path);
    }

    #[cfg(not(unix))]
    {
        shutdown_signal().await;
    }

    if let Some(h) = sync_handle {
        h.abort();
    }
    if let Some(h) = tcp_handle {
        h.abort();
    }

    Ok(())
}

async fn health_handler(State(state): State<AgentState>) -> impl IntoResponse {
    let uptime_secs = (Utc::now() - state.started_at).num_seconds().max(0);
    Json(serde_json::json!({
        "status": "ok",
        "service": "rageops-agent",
        "version": env!("CARGO_PKG_VERSION"),
        "agent_id": state.cfg.agent_id,
        "uptime_secs": uptime_secs,
    }))
}

async fn status_handler(State(state): State<AgentState>) -> impl IntoResponse {
    let latest = state.latest_radar_build.read().ok().and_then(|g| g.clone());
    let status = collect_status(&state.cfg, &state.client, latest).await;
    Json(status)
}

async fn logs_handler(
    State(state): State<AgentState>,
    Query(q): Query<LogsQuery>,
) -> impl IntoResponse {
    let lines = q.n.unwrap_or(150);
    match read_logs(&state.cfg.systemd_service, lines).await {
        Ok(text) => (StatusCode::OK, text).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")).into_response(),
    }
}

async fn logs_stream_handler(
    State(state): State<AgentState>,
    Query(q): Query<LogsQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, (StatusCode, String)> {
    let mut child = spawn_log_stream(&state.cfg.systemd_service, q.n.unwrap_or(40))
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")))?;
    let stdout = child.stdout.take().ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "failed to attach journalctl stdout".to_string(),
        )
    })?;
    let reader = BufReader::new(stdout);
    let lines = reader.lines();

    let stream = stream::unfold((lines, child), |(mut lines, child)| async move {
        match lines.next_line().await {
            Ok(Some(line)) => {
                let ev = Event::default().event("log").data(line);
                Some((Ok(ev), (lines, child)))
            }
            _ => None,
        }
    });

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
}

async fn control_handler(
    State(state): State<AgentState>,
    Path(action_raw): Path<String>,
) -> impl IntoResponse {
    let Some(action) = ControlAction::parse(&action_raw) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "action not allowed" })),
        )
            .into_response();
    };
    let outcome = execute_control(&state.cfg, action).await;
    let code = if outcome.ok {
        StatusCode::OK
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };
    (code, Json(outcome)).into_response()
}

async fn command_handler(
    State(state): State<AgentState>,
    Json(body): Json<CommandBody>,
) -> impl IntoResponse {
    let cmd = body.command.trim();
    if cmd.is_empty()
        || cmd.len() > 512
        || cmd.contains('\r')
        || cmd.contains('\n')
        || cmd.contains('\0')
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "invalid command" })),
        )
            .into_response();
    }

    let Some(pass) = state.cfg.read_rcon_password() else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "rcon_password not found in server.cfg" })),
        )
            .into_response();
    };

    match rcon::send_rcon(&state.cfg.rcon_addr, &pass, cmd, Duration::from_secs(2)).await {
        Ok(output) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "ok": true,
                "command": cmd,
                "output": output,
                "error": null,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "ok": false,
                "command": cmd,
                "output": "",
                "error": err.to_string(),
            })),
        )
            .into_response(),
    }
}

async fn artifacts_list_handler(State(state): State<AgentState>) -> impl IntoResponse {
    let latest_radar = state.latest_radar_build.read().ok().and_then(|g| g.clone());
    match artifacts::inventory(&state.cfg) {
        Ok(inv) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "symlink": inv.symlink,
                "active_build": inv.active_build,
                "previous_build": inv.previous_build,
                "latest_radar_build": latest_radar,
                "installed": inv.installed,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn artifacts_switch_handler(
    State(state): State<AgentState>,
    Json(body): Json<SwitchBody>,
) -> impl IntoResponse {
    match artifacts::switch_build(
        &state.cfg,
        &state.client,
        &body.build,
        body.restart,
        body.auto_rollback,
    )
    .await
    {
        Ok(outcome) => {
            let code = if outcome.ok {
                StatusCode::OK
            } else {
                StatusCode::BAD_GATEWAY
            };
            (code, Json(outcome)).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn artifacts_install_handler(
    State(state): State<AgentState>,
    Json(body): Json<InstallBody>,
) -> impl IntoResponse {
    match artifacts::install_from_url(
        &state.cfg,
        &state.client,
        &body.build,
        &body.url,
        body.restart,
        body.auto_rollback,
    )
    .await
    {
        Ok(outcome) => {
            let code = if outcome.ok {
                StatusCode::OK
            } else {
                StatusCode::BAD_GATEWAY
            };
            (code, Json(outcome)).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn artifacts_rollback_handler(State(state): State<AgentState>) -> impl IntoResponse {
    match artifacts::rollback_build(&state.cfg, &state.client).await {
        Ok(outcome) => {
            let code = if outcome.ok {
                StatusCode::OK
            } else {
                StatusCode::BAD_GATEWAY
            };
            (code, Json(outcome)).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn metrics_handler(State(state): State<AgentState>) -> impl IntoResponse {
    let latest = state.latest_radar_build.read().ok().and_then(|g| g.clone());
    let status = collect_status(&state.cfg, &state.client, latest).await;
    match status_to_telemetry(&status) {
        Some(report) => (StatusCode::OK, Json(report)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "server build symlink unavailable" })),
        )
            .into_response(),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_artifacts_and_control_validation_work() {
        let base =
            std::env::temp_dir().join(format!("rageops-agent-srv-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let artifacts_dir = base.join("artifacts");
        let b170 = artifacts_dir.join("b170");
        let b182 = artifacts_dir.join("b182");
        let symlink = base.join("server");
        std::fs::create_dir_all(&b170).unwrap();
        std::fs::create_dir_all(&b182).unwrap();
        artifacts::atomic_symlink_swap(&symlink, &b170, &artifacts_dir).unwrap();

        let cfg = AgentConfig {
            server_symlink: symlink,
            artifacts_dir,
            ..AgentConfig::default()
        };

        let app = build_router(AgentState {
            cfg,
            client: Client::new(),
            latest_radar_build: Arc::new(RwLock::new(Some("b182".to_string()))),
            started_at: Utc::now(),
        });

        let health = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);

        let bad_control = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/control/kill")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_control.status(), StatusCode::BAD_REQUEST);

        let switch_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/artifacts/switch")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"build":"b182","restart":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(switch_ok.status(), StatusCode::OK);

        let switch_traversal = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/artifacts/switch")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"build":"../etc","restart":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(switch_traversal.status(), StatusCode::BAD_REQUEST);

        let _ = std::fs::remove_dir_all(&base);
    }
}
