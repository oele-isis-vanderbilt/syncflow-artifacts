use dotenvy::dotenv;
use syncflow_artifacts::common::{AppConfig, logging};
use syncflow_artifacts::error::AppError;
use syncflow_artifacts::orchestrator::Orchestrator;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    let config = AppConfig::build(None)?;
    logging::init(&config.logging)?;

    tracing::info!(
        queue_capacity = config.queue_capacity.get(),
        max_concurrent_rooms = config.max_concurrent_rooms.get(),
        log_format = ?config.logging.format,
        "starting orchestrator"
    );

    let orchestrator = Orchestrator::new(config);

    orchestrator.start().await?;

    // Wait for Ctrl+C signal to stop the orchestrator
    tokio::signal::ctrl_c().await?;
    tracing::info!("received Ctrl+C, shutting down");

    orchestrator.stop().await;
    tracing::info!("orchestrator stopped");

    Ok(())
}
