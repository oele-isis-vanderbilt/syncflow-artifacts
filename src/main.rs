use std::net::SocketAddr;

use dotenvy::dotenv;
use syncflow_artifacts::api::{AppState, run_server};
use syncflow_artifacts::redis::RedisClient;
use tokio::signal::unix::{SignalKind, signal};

use syncflow_artifacts::common::{AppConfig, ArtifactsCrud, SessionCrud, logging};
use syncflow_artifacts::error::AppError;
use syncflow_artifacts::monitor::MonitorHandle;
use syncflow_artifacts::orchestrator::Orchestrator;
use syncflow_artifacts::room;
use syncflow_artifacts::seed;
use syncflow_client::ProjectClient;
use tokio_util::sync::CancellationToken;

async fn await_shutdown() {
    // Wait for shutdown signal
    let mut sigterm = signal(SignalKind::terminate()).expect("failed to register SIGTERM");
    let mut sigint = signal(SignalKind::interrupt()).expect("failed to register SIGINT");

    tokio::select! {
        _ = sigterm.recv() => {
            tracing::info!("received SIGTERM, shutting down");
        }
        _ = sigint.recv() => {
            tracing::info!("received SIGINT, shutting down");
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();

    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("orchestrator");
    let app_config = AppConfig::build(None)?;
    logging::init(&app_config.logging)?;

    match mode {
        "server" => {
            let redis_client = RedisClient::new_from_config(&app_config.redis).await?;
            let shutdown = CancellationToken::new();
            let monitor = MonitorHandle::new(
                redis_client.clone(),
                &app_config.redis,
                app_config.monitor.clone(),
                shutdown.clone(),
            );
            let session_crud = SessionCrud::new(redis_client.clone());
            let artifacts_crud = ArtifactsCrud::new(redis_client);
            let syncflow_client = ProjectClient::from(&app_config.syncflow);
            let app_state = AppState {
                session_crud,
                artifacts_crud,
                syncflow_client,
                ws_config: app_config.websocket.clone(),
                monitor,
            };

            let ip = app_config.host.parse().expect("Invalid host Ip");
            let port = app_config.port;
            let socket_addr = SocketAddr::new(ip, port);

            let on_signal = shutdown.clone();
            tokio::spawn(async move {
                await_shutdown().await;
                on_signal.cancel();
            });
            run_server(app_state, socket_addr, shutdown).await?;
            tracing::info!("shutdown complete");
            Ok(())
        }
        "room" => {
            // Room mode: session from environment variables, Redis from config
            let exit_code = room::run(&app_config.redis).await;
            std::process::exit(exit_code);
        }
        "seed" => {
            // Writes generated test transcripts to Redis with no TTL.
            let plan = seed::parse_args(args.get(2..).unwrap_or_default())?;
            let total = seed::run(&app_config.redis, &plan).await?;
            tracing::info!(session_id = %plan.session_id, total, "seed complete");
            Ok(())
        }
        "stream-worker" => {
            // Stream worker mode: claims sessions from Redis Stream, processes them
            let exit_code = room::stream_worker::run(&app_config).await;
            std::process::exit(exit_code);
        }
        _ => {
            // Orchestrator mode: full config, signal handling, graceful shutdown

            let orchestrator = Orchestrator::new(app_config);
            orchestrator.start().await?;

            await_shutdown().await;

            orchestrator.stop().await;
            tracing::info!("shutdown complete");

            Ok(())
        }
    }
}
