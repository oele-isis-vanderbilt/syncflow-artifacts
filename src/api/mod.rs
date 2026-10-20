mod artifacts;
mod health;
pub mod models;
mod sessions;
pub mod ws;
use syncflow_client::ProjectClient;
use tokio::net::TcpListener;
use tower_http::services::{ServeDir, ServeFile};

use crate::common::{ArtifactsCrud, SessionCrud, WebSocketConfig};
use std::net::SocketAddr;

#[derive(Clone)]
pub struct AppState {
    pub session_crud: SessionCrud,
    pub artifacts_crud: ArtifactsCrud,
    pub syncflow_client: ProjectClient,
    pub ws_config: WebSocketConfig,
}

/// Builds the API router with all routes and the static web UI.
pub fn router(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(health::health))
        .route("/api/sessions", axum::routing::get(sessions::list_sessions))
        .route(
            "/api/sessions/latest",
            axum::routing::get(sessions::get_latest_session),
        )
        .route(
            "/api/sessions/{session_id}",
            axum::routing::get(sessions::get_session_details_syncflow),
        )
        .route(
            "/api/artifacts",
            axum::routing::post(artifacts::query_artifacts),
        )
        .route("/api/artifacts/ws", axum::routing::get(ws::ws_handler))
        .nest_service(
            "/web",
            ServeDir::new("web/build").not_found_service(ServeFile::new("web/build/index.html")),
        )
        .with_state(state)
}

/// Binds `addr` and serves the API until the server stops.
pub async fn run_server(state: AppState, addr: SocketAddr) -> Result<(), std::io::Error> {
    let app = router(state);
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("API server listening on {}", addr);
    axum::serve(listener, app).await
}
