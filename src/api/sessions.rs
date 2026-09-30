use crate::{api::AppState, common::SessionRecord, redis::ClientError};
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for ClientError {
    fn into_response(self) -> Response {
        match self {
            ClientError::Redis(e) => {
                let body = Json(serde_json::json!({
                    "error": "Redis error",
                    "details": e.to_string(),
                }));
                (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
            }
        }
    }
}

pub async fn list_sessions(
    State(state): State<AppState>,
) -> Result<Json<Vec<SessionRecord>>, ClientError> {
    let sessions = state.session_crud.list_all_sessions().await?;
    Ok(Json(sessions))
}
