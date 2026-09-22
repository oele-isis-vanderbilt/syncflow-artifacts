use dotenvy::dotenv;
use syncflow_artifacts::common::AppConfig;
use syncflow_artifacts::error::AppError;
use syncflow_artifacts::orchestrator::Orchestrator;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    let config = AppConfig::build(None)?;

    let orchestrator = Orchestrator::new(config);

    orchestrator.start().await?;

    // Wait for Ctrl+C signal to stop the orchestrator
    tokio::signal::ctrl_c().await?;
    println!("Received Ctrl+C, shutting down...");

    orchestrator.stop().await;

    Ok(())
}
