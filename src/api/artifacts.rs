use std::time::Instant;

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    api::{AppState, monitor::ClientIp},
    common::Artifact,
    error::AppError,
    monitor::{ApiEvent, RequestOrigin},
};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct ArtifactRequest {
    pub kind: String,
    pub session_id: String,
    pub participant_id: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
}

/// Runs an artifact query and records it for the mirror before returning; shared by
/// the HTTP route and the WebSocket endpoint.
pub(crate) async fn fetch_artifacts(
    state: &AppState,
    request: &ArtifactRequest,
    origin: RequestOrigin,
) -> Result<Vec<Artifact>, AppError> {
    let started = Instant::now();
    let served_at = chrono::Utc::now();
    let result: Result<Vec<(String, Artifact)>, AppError> = state
        .artifacts_crud
        .get_participant_artifacts_with_keys(
            &request.kind,
            &request.session_id,
            &request.participant_id,
            request.start_ts,
            request.end_ts,
        )
        .await
        .map_err(AppError::from);

    let (status, error, artifact_keys) = match &result {
        Ok(found) => (
            200,
            None,
            found.iter().map(|(key, _)| key.clone()).collect(),
        ),
        Err(err) => (err.status().as_u16(), Some(err.safe_message()), Vec::new()),
    };
    let event = ApiEvent {
        replica_id: state.monitor.replica_id().to_string(),
        origin,
        request: request.clone(),
        served_at,
        latency_ms: started.elapsed().as_millis() as u64,
        status,
        error,
        artifact_keys,
    };
    state.monitor.record(&event).await;

    Ok(result?.into_iter().map(|(_, artifact)| artifact).collect())
}

#[axum::debug_handler]
pub async fn query_artifacts(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    axum::Json(request): axum::Json<ArtifactRequest>,
) -> Result<Json<Vec<Artifact>>, AppError> {
    let origin = RequestOrigin::http(client_ip);
    Ok(Json(fetch_artifacts(&state, &request, origin).await?))
}
