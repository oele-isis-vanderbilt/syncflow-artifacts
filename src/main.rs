use axum::{Router, routing::get};
use dotenvy::dotenv;

use syncflow_artifacts::common::{AppConfig, TranscriptArtifact, TranscriptArtifactRequest};
use syncflow_artifacts::error::AppError;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();

    let app_config = AppConfig::build(None)?;
    // build our application with a single route
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));

    let address = format!("{}:{}", app_config.host, app_config.port);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(&address).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
