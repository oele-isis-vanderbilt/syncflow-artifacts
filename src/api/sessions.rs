use crate::{
    api::{AppState, models::SessionDetails},
    common::SessionRecord,
    error::AppError,
    syncflow::get_session_details,
};
use axum::{
    Json,
    extract::{Path, State},
};

/// Lists every session recorded in Redis.
pub async fn list_sessions(
    State(state): State<AppState>,
) -> Result<Json<Vec<SessionRecord>>, AppError> {
    let sessions = state.session_crud.list_all_sessions().await?;
    Ok(Json(sessions))
}

/// Fetches a session's details from the SyncFlow project API.
pub async fn get_session_details_syncflow(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<SessionDetails>, AppError> {
    let session = get_session_details(&state.syncflow_client, &session_id).await?;
    Ok(Json(session.into()))
}
