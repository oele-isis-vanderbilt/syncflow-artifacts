use axum::{Router, routing::get};
use dotenvy::dotenv;

use syncflow_artifacts::common::{AppConfig, logging};
use syncflow_artifacts::error::AppError;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();

    let app_config = AppConfig::build(None)?;
    logging::init(&app_config.logging)?;
    // build our application with a single route
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));

    let address = format!("{}:{}", app_config.host, app_config.port);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address, "HTTP server listening");
    axum::serve(listener, app).await?;

    Ok(())
}
