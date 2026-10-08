use axum::{Json, extract::State};
use serde::Deserialize;
use ts_rs::TS;

use crate::{api::AppState, common::Artifact, error::AppError};

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct ArtifactRequest {
    pub kind: String,
    pub session_id: String,
    pub participant_id: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
}

/// Runs an artifact query; shared by the HTTP route and the WebSocket endpoint.
pub(crate) async fn fetch_artifacts(
    state: &AppState,
    request: &ArtifactRequest,
) -> Result<Vec<Artifact>, AppError> {
    let artifacts = state
        .artifacts_crud
        .get_participant_artifacts(
            &request.kind,
            &request.session_id,
            &request.participant_id,
            request.start_ts,
            request.end_ts,
        )
        .await?;
    Ok(artifacts)
}

#[axum::debug_handler]
pub async fn query_artifacts(
    State(state): State<AppState>,
    axum::Json(request): axum::Json<ArtifactRequest>,
) -> Result<Json<Vec<Artifact>>, AppError> {
    Ok(Json(fetch_artifacts(&state, &request).await?))
}
