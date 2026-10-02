use axum::{Json, extract::State, response::IntoResponse};
use serde::Deserialize;
use ts_rs::TS;

use crate::{
    api::AppState,
    common::{Artifact, ArtifactsCrudError},
};

impl IntoResponse for ArtifactsCrudError {
    fn into_response(self) -> axum::response::Response {
        let status_code = match self {
            ArtifactsCrudError::MissingField(_) => axum::http::StatusCode::BAD_REQUEST,
            ArtifactsCrudError::RedisClient(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = Json(serde_json::json!({
            "error": self.to_string(),
        }));

        (status_code, body).into_response()
    }
}

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct ArtifactRequest {
    pub kind: String,
    pub session_id: String,
    pub participant_id: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
}

#[axum::debug_handler]
pub async fn query_artifacts(
    State(state): State<AppState>,
    axum::Json(request): axum::Json<ArtifactRequest>,
) -> Result<Json<Vec<Artifact>>, ArtifactsCrudError> {
    // Implementation for querying artifacts
    state
        .artifacts_crud
        .get_participant_artifacts(
            &request.kind,
            &request.session_id,
            &request.participant_id,
            request.start_ts,
            request.end_ts,
        )
        .await
        .map(|art: Vec<Artifact>| Json(art))
}
