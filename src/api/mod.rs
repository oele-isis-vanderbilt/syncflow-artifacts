mod artifacts;
pub mod models;
mod sessions;
use syncflow_client::ProjectClient;
use tokio::net::TcpListener;

use crate::common::{ArtifactsCrud, SessionCrud};
use std::net::SocketAddr;

#[derive(Clone)]
pub struct AppState {
    pub session_crud: SessionCrud,
    pub artifacts_crud: ArtifactsCrud,
    pub syncflow_client: ProjectClient,
}

pub async fn run_server(state: AppState, addr: SocketAddr) -> Result<(), std::io::Error> {
    let app = axum::Router::new()
        .route("/sessions", axum::routing::get(sessions::list_sessions))
        .route(
            "/sessions/{session_id}",
            axum::routing::get(sessions::get_session_details_syncflow),
        )
        .route(
            "/artifacts",
            axum::routing::post(artifacts::query_artifacts),
        )
        .with_state(state);
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("API server listening on {}", addr);
    axum::serve(listener, app).await
}
