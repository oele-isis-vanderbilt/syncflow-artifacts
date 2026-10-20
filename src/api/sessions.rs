use crate::{
    api::{AppState, models::SessionDetails},
    common::SessionRecord,
    error::AppError,
    syncflow::get_session_details,
};
use axum::{
    Json,
    extract::{Path, State},
    http::header,
};

/// `Cache-Control` for `GET /api/sessions/latest`: a hint that clients poll every 2 minutes.
const LATEST_SESSION_CACHE_CONTROL: &str = "max-age=120";

/// Lists every session recorded in Redis.
pub async fn list_sessions(
    State(state): State<AppState>,
) -> Result<Json<Vec<SessionRecord>>, AppError> {
    let sessions = state.session_crud.list_all_sessions().await?;
    Ok(Json(sessions))
}

/// Returns the most recently started active session; 404 when none is active.
pub async fn get_latest_session(
    State(state): State<AppState>,
) -> Result<([(header::HeaderName, &'static str); 1], Json<SessionRecord>), AppError> {
    let session = state
        .session_crud
        .latest_active_session()
        .await?
        .ok_or(AppError::NoActiveSession)?;
    Ok((
        [(header::CACHE_CONTROL, LATEST_SESSION_CACHE_CONTROL)],
        Json(session),
    ))
}

/// Fetches a session's details from the SyncFlow project API.
pub async fn get_session_details_syncflow(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<SessionDetails>, AppError> {
    let session = get_session_details(&state.syncflow_client, &session_id).await?;
    Ok(Json(session.into()))
}
