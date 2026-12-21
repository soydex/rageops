mod artifacts;
mod config;
mod lifecycle;
mod metrics;
mod rcon;
mod server;
mod telemetry;

use crate::config::AgentConfig;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use reqwest::Client;
use std::path::PathBuf;
use std::time::Duration;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "rageops-agent",
    version,
    about = "RAGE / Cfx.re Linux server daemon & CLI"
)]
struct Cli {
    #[arg(long, default_value = "/etc/rageops/agent.toml")]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Serve,
    InitConfig {
        #[arg(long)]
        output: Option<PathBuf>,
    },
    Status,
    Rcon {
        command: String,
        #[arg(long)]
        addr: Option<String>,
        #[arg(long)]
        password: Option<String>,
    },
    Artifacts {
        #[command(subcommand)]
        action: ArtifactCommand,
    },
    InspectSymlink,
}

#[derive(Subcommand)]
enum ArtifactCommand {
    List,
    Switch {
        build: String,
        #[arg(long, default_value_t = true)]
        restart: bool,
        #[arg(long, default_value_t = true)]
        auto_rollback: bool,
    },
    Install {
        build: String,
        url: String,
        #[arg(long, default_value_t = true)]
        restart: bool,
        #[arg(long, default_value_t = true)]
        auto_rollback: bool,
    },
    Rollback,
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();

    match cli.command {
        Command::Serve => {
            let cfg = AgentConfig::load(&cli.config)
                .with_context(|| format!("loading config {}", cli.config.display()))?;
            server::run_daemon(cfg).await
        }
        Command::InitConfig { output } => {
            let cfg = AgentConfig::default().to_toml_string()?;
            if let Some(path) = output {
                if let Some(parent) = path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, cfg)?;
                println!("wrote {}", path.display());
            } else {
                print!("{cfg}");
            }
            Ok(())
        }
        Command::Status => {
            let cfg = AgentConfig::load(&cli.config)?;
            let client = Client::new();
            let status = metrics::collect_status(&cfg, &client, None).await;
            println!("{}", serde_json::to_string_pretty(&status)?);
            Ok(())
        }
        Command::Rcon {
            command,
            addr,
            password,
        } => {
            let file_cfg = AgentConfig::load(&cli.config).ok();
            let target_addr = addr
                .or_else(|| file_cfg.as_ref().map(|c| c.rcon_addr.clone()))
                .unwrap_or_else(|| "127.0.0.1:30120".to_string());
            let pass = password
                .or_else(|| file_cfg.as_ref().and_then(|c| c.read_rcon_password()))
                .context("rcon password not provided and not found in server.cfg")?;

            let output =
                rcon::send_rcon(&target_addr, &pass, &command, Duration::from_secs(2)).await?;
            if !output.is_empty() {
                println!("{output}");
            }
            Ok(())
        }
        Command::Artifacts { action } => {
            let cfg = AgentConfig::load(&cli.config)?;
            let client = Client::new();
            match action {
                ArtifactCommand::List => {
                    let inv = artifacts::inventory(&cfg)?;
                    println!("{}", serde_json::to_string_pretty(&inv)?);
                }
                ArtifactCommand::Switch {
                    build,
                    restart,
                    auto_rollback,
                } => {
                    let outcome =
                        artifacts::switch_build(&cfg, &client, &build, restart, auto_rollback)
                            .await?;
                    println!("{}", serde_json::to_string_pretty(&outcome)?);
                }
                ArtifactCommand::Install {
                    build,
                    url,
                    restart,
                    auto_rollback,
                } => {
                    let outcome = artifacts::install_from_url(
                        &cfg,
                        &client,
                        &build,
                        &url,
                        restart,
                        auto_rollback,
                    )
                    .await?;
                    println!("{}", serde_json::to_string_pretty(&outcome)?);
                }
                ArtifactCommand::Rollback => {
                    let outcome = artifacts::rollback_build(&cfg, &client).await?;
                    println!("{}", serde_json::to_string_pretty(&outcome)?);
                }
            }
            Ok(())
        }
        Command::InspectSymlink => {
            let cfg = AgentConfig::load(&cli.config)?;
            let resolved = std::fs::read_link(&cfg.server_symlink)
                .with_context(|| format!("reading symlink {}", cfg.server_symlink.display()))?;
            let payload = serde_json::json!({
                "agent_id": cfg.agent_id,
                "platform": cfg.platform,
                "symlink": cfg.server_symlink,
                "target": resolved,
            });
            println!("{}", serde_json::to_string_pretty(&payload)?);
            Ok(())
        }
    }
}
