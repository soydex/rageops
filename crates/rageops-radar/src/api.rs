use crate::db::{CollectorStatus, Database};
use crate::feed;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures_util::stream::{self, Stream, StreamExt};
use rageops_core::{
    AgentTelemetryReport, ArtifactRecord, BuildStabilitySummary, EcosystemSnapshot,
    ForumAnnouncement, NativeChangeKind, NativeDiff, NativeEntry, Platform, RadarEvent,
};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::time::Duration;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub events: broadcast::Sender<RadarEvent>,
    pub agent_token: Option<String>,
    pub public_url: String,
    pub started_at: chrono::DateTime<Utc>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    uptime_secs: i64,
}

#[derive(Serialize)]
struct OverviewResponse {
    service: &'static str,
    version: &'static str,
    indexed_natives: u64,
    latest_artifacts: Vec<ArtifactRecord>,
    latest_native_diffs: Vec<NativeDiff>,
    latest_announcements: Vec<ForumAnnouncement>,
    ecosystem: Option<EcosystemSnapshot>,
    stability: Vec<BuildStabilitySummary>,
    collectors: Vec<CollectorStatus>,
}

#[derive(Deserialize)]
struct ArtifactsQuery {
    platform: Option<String>,
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct NativeDiffsQuery {
    namespace: Option<String>,
    kind: Option<String>,
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct NativeSearchQuery {
    q: String,
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct AnnouncementsQuery {
    min_relevance: Option<u32>,
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct LimitQuery {
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct NativeDetailQuery {
    namespace: String,
    hash: String,
}

#[derive(Deserialize)]
struct BuildDetailQuery {
    build: String,
}

#[derive(Serialize)]
struct NativeIndexItem {
    namespace: String,
    hash: String,
    name: String,
}

#[derive(Serialize)]
struct NativeDetailResponse {
    entry: NativeEntry,
    diffs: Vec<NativeDiff>,
    related: Vec<NativeEntry>,
}

#[derive(Serialize)]
struct BuildDetailResponse {
    build: String,
    records: Vec<ArtifactRecord>,
    stability: Vec<BuildStabilitySummary>,
    live_server_count: u64,
}

pub fn build_router(state: AppState, cors_origins: &[String]) -> Router {
    let cors = build_cors(cors_origins);

    Router::new()
        .route("/", get(root_handler))
        .route("/health", get(health_handler))
        .route("/api/v1/overview", get(overview_handler))
        .route("/api/v1/artifacts", get(artifacts_handler))
        .route("/api/v1/builds/detail", get(build_detail_handler))
        .route("/api/v1/natives/diffs", get(native_diffs_handler))
        .route("/api/v1/natives/search", get(native_search_handler))
        .route("/api/v1/natives/detail", get(native_detail_handler))
        .route("/api/v1/natives/index", get(native_index_handler))
        .route("/api/v1/announcements", get(announcements_handler))
        .route("/api/v1/ecosystem/latest", get(ecosystem_latest_handler))
        .route("/api/v1/ecosystem/history", get(ecosystem_history_handler))
        .route("/api/v1/stability", get(stability_handler))
        .route("/api/v1/collectors", get(collectors_handler))
        .route("/api/v1/feed.xml", get(atom_feed_handler))
        .route("/api/v1/agent/telemetry", post(agent_telemetry_handler))
        .route("/api/v1/events", get(events_sse_handler))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn build_cors(origins: &[String]) -> CorsLayer {
    let base = CorsLayer::new().allow_methods([Method::GET, Method::POST, Method::OPTIONS]);
    if origins.is_empty() || origins.iter().any(|o| o == "*") {
        base.allow_origin(Any).allow_headers(Any)
    } else {
        let parsed: Vec<HeaderValue> = origins
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect();
        base.allow_origin(parsed).allow_headers(Any)
    }
}

async fn root_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "service": "rageops-radar",
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": [
            "/health",
            "/api/v1/overview",
            "/api/v1/artifacts",
            "/api/v1/builds/detail?build=",
            "/api/v1/natives/diffs",
            "/api/v1/natives/search?q=",
            "/api/v1/natives/detail?namespace=&hash=",
            "/api/v1/natives/index",
            "/api/v1/announcements",
            "/api/v1/ecosystem/latest",
            "/api/v1/ecosystem/history",
            "/api/v1/stability",
            "/api/v1/collectors",
            "/api/v1/feed.xml",
            "/api/v1/agent/telemetry",
            "/api/v1/events"
        ]
    }))
}

async fn health_handler(State(state): State<AppState>) -> impl IntoResponse {
    let uptime_secs = (Utc::now() - state.started_at).num_seconds().max(0);
    Json(HealthResponse {
        status: "ok",
        service: "rageops-radar",
        version: env!("CARGO_PKG_VERSION"),
        uptime_secs,
    })
}

async fn overview_handler(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let indexed_natives = state.db.total_indexed_natives().map_err(internal_err)?;
    let latest_artifacts = state.db.list_artifacts(None, 10).map_err(internal_err)?;
    let latest_native_diffs = state
        .db
        .list_native_diffs(None, None, 15)
        .map_err(internal_err)?;
    let latest_announcements = state.db.list_announcements(0, 10).map_err(internal_err)?;
    let ecosystem = state.db.latest_ecosystem_snapshot().map_err(internal_err)?;
    let stability = state
        .db
        .build_stability_summaries(10)
        .map_err(internal_err)?;
    let collectors = state.db.list_collector_statuses().map_err(internal_err)?;

    Ok((
        [(header::CACHE_CONTROL, "public, max-age=30")],
        Json(OverviewResponse {
            service: "rageops-radar",
            version: env!("CARGO_PKG_VERSION"),
            indexed_natives,
            latest_artifacts,
            latest_native_diffs,
            latest_announcements,
            ecosystem,
            stability,
            collectors,
        }),
    ))
}

async fn artifacts_handler(
    State(state): State<AppState>,
    Query(q): Query<ArtifactsQuery>,
) -> Result<Json<Vec<ArtifactRecord>>, (StatusCode, String)> {
    let platform = q.platform.as_deref().map(Platform::from_str_lossy);
    let rows = state
        .db
        .list_artifacts(platform, q.limit.unwrap_or(50))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn native_diffs_handler(
    State(state): State<AppState>,
    Query(q): Query<NativeDiffsQuery>,
) -> Result<Json<Vec<NativeDiff>>, (StatusCode, String)> {
    let kind = q.kind.as_deref().map(NativeChangeKind::from_str_lossy);
    let rows = state
        .db
        .list_native_diffs(q.namespace.as_deref(), kind, q.limit.unwrap_or(50))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn native_search_handler(
    State(state): State<AppState>,
    Query(q): Query<NativeSearchQuery>,
) -> Result<Json<Vec<NativeEntry>>, (StatusCode, String)> {
    if q.q.trim().len() < 2 {
        return Err((
            StatusCode::BAD_REQUEST,
            "query parameter q must contain at least 2 characters".to_string(),
        ));
    }
    let rows = state
        .db
        .search_natives(&q.q, q.limit.unwrap_or(40))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn announcements_handler(
    State(state): State<AppState>,
    Query(q): Query<AnnouncementsQuery>,
) -> Result<Json<Vec<ForumAnnouncement>>, (StatusCode, String)> {
    let rows = state
        .db
        .list_announcements(q.min_relevance.unwrap_or(0), q.limit.unwrap_or(40))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn ecosystem_latest_handler(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    match state.db.latest_ecosystem_snapshot().map_err(internal_err)? {
        Some(snap) => Ok(Json(snap).into_response()),
        None => Ok((StatusCode::NOT_FOUND, "no ecosystem snapshot captured yet").into_response()),
    }
}

async fn ecosystem_history_handler(
    State(state): State<AppState>,
    Query(q): Query<LimitQuery>,
) -> Result<Json<Vec<EcosystemSnapshot>>, (StatusCode, String)> {
    let rows = state
        .db
        .list_ecosystem_history(q.limit.unwrap_or(48))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn stability_handler(
    State(state): State<AppState>,
    Query(q): Query<LimitQuery>,
) -> Result<Json<Vec<BuildStabilitySummary>>, (StatusCode, String)> {
    let rows = state
        .db
        .build_stability_summaries(q.limit.unwrap_or(25))
        .map_err(internal_err)?;
    Ok(Json(rows))
}

async fn collectors_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<CollectorStatus>>, (StatusCode, String)> {
    let rows = state.db.list_collector_statuses().map_err(internal_err)?;
    Ok(Json(rows))
}

async fn agent_telemetry_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(report): Json<AgentTelemetryReport>,
) -> Result<StatusCode, (StatusCode, String)> {
    let Some(expected) = &state.agent_token else {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "telemetry ingestion disabled: RAGEOPS_AGENT_TOKEN is not configured".to_string(),
        ));
    };

    let provided = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));

    let authorized =
        provided.is_some_and(|token| constant_time_eq(token.as_bytes(), expected.as_bytes()));
    if !authorized {
        return Err((
            StatusCode::UNAUTHORIZED,
            "invalid agent bearer token".to_string(),
        ));
    }

    if report.agent_id.trim().is_empty()
        || report.agent_id.len() > 64
        || report.server_build.trim().is_empty()
        || report.server_build.len() > 64
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "agent_id and server_build are required (max 64 chars)".to_string(),
        ));
    }

    state
        .db
        .insert_agent_telemetry(&report)
        .map_err(internal_err)?;

    Ok(StatusCode::ACCEPTED)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn events_sse_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.events.subscribe();
    let initial = stream::once(std::future::ready(Ok(Event::default()
        .event("connected")
        .data("ok"))));
    let updates = stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(ev) => {
                    let payload = serde_json::to_string(&ev).unwrap_or_default();
                    let event = Event::default().event("radar").data(payload);
                    return Some((Ok(event), rx));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    });

    Sse::new(initial.chain(updates)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("keep-alive"),
    )
}

async fn native_detail_handler(
    State(state): State<AppState>,
    Query(q): Query<NativeDetailQuery>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let Some(entry) = state
        .db
        .get_native_entry(&q.namespace, &q.hash)
        .map_err(internal_err)?
    else {
        return Ok((StatusCode::NOT_FOUND, "native not found").into_response());
    };
    let diffs = state
        .db
        .list_native_diffs_for_hash(&entry.namespace, &entry.hash, 20)
        .map_err(internal_err)?;
    let related = state
        .db
        .list_natives_in_namespace(&entry.namespace, &entry.hash, 12)
        .map_err(internal_err)?;

    Ok(Json(NativeDetailResponse {
        entry,
        diffs,
        related,
    })
    .into_response())
}

async fn native_index_handler(
    State(state): State<AppState>,
    Query(q): Query<LimitQuery>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let rows = state
        .db
        .list_native_index(q.limit.unwrap_or(1500))
        .map_err(internal_err)?;
    let out: Vec<NativeIndexItem> = rows
        .into_iter()
        .map(|(namespace, hash, name)| NativeIndexItem {
            namespace,
            hash,
            name,
        })
        .collect();
    Ok(([(header::CACHE_CONTROL, "public, max-age=1800")], Json(out)))
}

async fn build_detail_handler(
    State(state): State<AppState>,
    Query(q): Query<BuildDetailQuery>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let build = q.build.trim();
    if build.is_empty() {
        return Ok((StatusCode::BAD_REQUEST, "build parameter required").into_response());
    }
    let records = state
        .db
        .list_artifacts_by_build(build)
        .map_err(internal_err)?;
    let stability: Vec<BuildStabilitySummary> = state
        .db
        .build_stability_summaries(100)
        .map_err(internal_err)?
        .into_iter()
        .filter(|s| s.server_build == build)
        .collect();
    let live_server_count = state
        .db
        .latest_ecosystem_snapshot()
        .map_err(internal_err)?
        .and_then(|snap| {
            snap.top_builds
                .into_iter()
                .find(|b| b.key == build)
                .map(|b| b.count)
        })
        .unwrap_or(0);

    if records.is_empty() && stability.is_empty() && live_server_count == 0 {
        return Ok((StatusCode::NOT_FOUND, "build not found").into_response());
    }

    Ok(Json(BuildDetailResponse {
        build: build.to_string(),
        records,
        stability,
        live_server_count,
    })
    .into_response())
}

async fn atom_feed_handler(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let artifacts = state.db.list_artifacts(None, 20).map_err(internal_err)?;
    let diffs = state
        .db
        .list_native_diffs(None, None, 20)
        .map_err(internal_err)?;
    let announcements = state.db.list_announcements(0, 20).map_err(internal_err)?;
    let xml = feed::render_atom_feed(&state.public_url, &artifacts, &diffs, &announcements);
    Ok((
        [
            (header::CONTENT_TYPE, "application/atom+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=180"),
        ],
        xml,
    ))
}

fn internal_err(err: anyhow::Error) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_and_agent_telemetry_routes_work() {
        let db = Database::open_in_memory().unwrap();
        let (tx, _) = broadcast::channel(16);
        let app = build_router(
            AppState {
                db,
                events: tx,
                agent_token: Some("secret-token".into()),
                public_url: "https://radar.soydex.dev".into(),
                started_at: Utc::now(),
            },
            &["*".to_string()],
        );

        let health_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);

        let feed_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/feed.xml")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(feed_resp.status(), StatusCode::OK);

        let body = serde_json::to_string(&AgentTelemetryReport {
            agent_id: "node-1".into(),
            platform: Platform::FivemEnhanced,
            server_build: "b170".into(),
            players_online: 10,
            tick_rate_hz: Some(60.0),
            tick_p95_ms: Some(11.2),
            cpu_percent: Some(15.0),
            memory_mb: Some(512),
            uptime_secs: 3600,
            crashes_24h: 0,
            reported_at: Utc::now(),
        })
        .unwrap();

        let unauth_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/agent/telemetry")
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        let auth_resp = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/agent/telemetry")
                    .header("content-type", "application/json")
                    .header("authorization", "Bearer secret-token")
                    .body(Body::from(body.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(auth_resp.status(), StatusCode::ACCEPTED);

        let closed_db = Database::open_in_memory().unwrap();
        let (tx2, _) = broadcast::channel(4);
        let closed_app = build_router(
            AppState {
                db: closed_db,
                events: tx2,
                agent_token: None,
                public_url: "https://radar.soydex.dev".into(),
                started_at: Utc::now(),
            },
            &["*".to_string()],
        );
        let closed_resp = closed_app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/agent/telemetry")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(closed_resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
