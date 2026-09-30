mod sessions;
mod artifacts;
use tokio::net::TcpListener;

use crate::common::{ArtifactsCrud, SessionCrud};
use std::net::SocketAddr;

#[derive(Clone)]
pub struct AppState {
    pub session_crud: SessionCrud,
    pub artifacts_crud: ArtifactsCrud,
}

pub async fn run_server(state: AppState, addr: SocketAddr) -> Result<(), std::io::Error> {
    let app = axum::Router::new()
        .route("/sessions", axum::routing::get(sessions::list_sessions))
        // .route("/artifacts", axum::routing::get(artifacts::list_artifacts))
        .with_state(state);
    let listener = TcpListener::bind(addr).await?;                                                                           
    tracing::info!("API server listening on {}", addr);                                                                       
    axum::serve(listener, app).await                     
}