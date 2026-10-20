use axum::{Json, extract::State};
use serde::Deserialize;
use ts_rs::TS;

use crate::{api::AppState, common::Artifact, error::AppError};

#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct ArtifactRequest {
    pub kind: String,
    /// Session to read from; omit (or send "") to merge artifacts from all active sessions.
    #[serde(default)]
    #[ts(optional)]
    pub session_id: Option<String>,
    pub participant_id: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
}

impl ArtifactRequest {
    /// The requested session, treating an empty string as "not set".
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref().filter(|s| !s.is_empty())
    }
}

/// Runs an artifact query; shared by the HTTP route and the WebSocket endpoint.
///
/// Without a session ID, reads the most recently started active sessions (capped by
/// `api.max_merged_sessions`) and returns their artifacts merged in time order.
pub(crate) async fn fetch_artifacts(
    state: &AppState,
    request: &ArtifactRequest,
) -> Result<Vec<Artifact>, AppError> {
    let crud = &state.artifacts_crud;
    let artifacts = match request.session_id() {
        Some(session_id) => {
            crud.get_participant_artifacts(
                &request.kind,
                session_id,
                &request.participant_id,
                request.start_ts,
                request.end_ts,
            )
            .await?
        }
        None => {
            let session_ids = state
                .session_crud
                .list_active_session_ids(state.api_config.max_merged_sessions.get())
                .await?;
            tracing::debug!(
                sessions = session_ids.len(),
                participant_id = %request.participant_id,
                "merging artifacts across active sessions"
            );
            crud.get_participant_artifacts_merged(
                &request.kind,
                &session_ids,
                &request.participant_id,
                request.start_ts,
                request.end_ts,
            )
            .await?
        }
    };
    Ok(artifacts)
}

#[axum::debug_handler]
pub async fn query_artifacts(
    State(state): State<AppState>,
    axum::Json(request): axum::Json<ArtifactRequest>,
) -> Result<Json<Vec<Artifact>>, AppError> {
    Ok(Json(fetch_artifacts(&state, &request).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: serde_json::Value) -> ArtifactRequest {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn session_id_is_optional_and_empty_means_unset() {
        let base = serde_json::json!({ "kind": "transcript", "participant_id": "p1" });
        assert_eq!(parse(base.clone()).session_id(), None);

        let mut with = base.clone();
        with["session_id"] = "".into();
        assert_eq!(parse(with.clone()).session_id(), None);
        with["session_id"] = serde_json::Value::Null;
        assert_eq!(parse(with.clone()).session_id(), None);
        with["session_id"] = "s1".into();
        assert_eq!(parse(with).session_id(), Some("s1"));
    }
}
