//! Application error hierarchy.
//!
//! Each subsystem owns one error enum next to its code (`redis::ClientError`,
//! `common::ArtifactsCrudError`, `common::QueueError`, `syncflow::SyncFlowError`),
//! and external errors are wrapped once, in the subsystem that calls them.
//! `AppError` has one `#[from]` variant per subsystem, so `?` always converts in
//! a single step. HTTP status codes are decided only in `AppError::status`.

use axum::{Json, http::StatusCode, response::IntoResponse};
use config::ConfigError;
use std::io;
use syncflow_client::ProjectClientError;
use thiserror::Error;

use crate::common::{ArtifactsCrudError, QueueError};
use crate::redis::ClientError;
use crate::syncflow::SyncFlowError;

/// Top-level error returned by entry points, launchers and API handlers.
#[derive(Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error("Failed to initialize logging: {0}")]
    Logging(String),

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Redis(#[from] ClientError),

    #[error(transparent)]
    Artifacts(#[from] ArtifactsCrudError),

    #[error(transparent)]
    Queue(#[from] QueueError),

    #[error(transparent)]
    SyncFlow(#[from] SyncFlowError),

    #[error("Failed to launch room task: {0}")]
    Launch(String),
}

impl AppError {
    /// HTTP status for this error when it is returned from an API handler.
    pub fn status(&self) -> StatusCode {
        match self {
            AppError::Artifacts(ArtifactsCrudError::MissingField(_))
            | AppError::Redis(ClientError::InvalidKeyComponent { .. })
            | AppError::Artifacts(ArtifactsCrudError::RedisClient(
                ClientError::InvalidKeyComponent { .. },
            )) => StatusCode::BAD_REQUEST,
            AppError::SyncFlow(SyncFlowError::Api(ProjectClientError::ReqwestError(e)))
                if e.status().map(|s| s.as_u16()) == Some(404) =>
            {
                StatusCode::NOT_FOUND
            }
            AppError::SyncFlow(_) => StatusCode::BAD_GATEWAY,
            AppError::Config(_)
            | AppError::Logging(_)
            | AppError::Io(_)
            | AppError::Redis(_)
            | AppError::Artifacts(ArtifactsCrudError::RedisClient(_))
            | AppError::Queue(_)
            | AppError::Launch(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status();
        // Client errors explain themselves; server and upstream errors are logged
        // and kept out of the response, since their messages can carry hosts or URLs.
        let message = if status.is_server_error() {
            tracing::error!(status = status.as_u16(), error = %self, "request failed");
            status
                .canonical_reason()
                .unwrap_or("Internal Server Error")
                .to_string()
        } else {
            self.to_string()
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_field_is_bad_request() {
        let err: AppError = ArtifactsCrudError::MissingField("session_id".to_string()).into();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn invalid_key_component_is_bad_request() {
        let invalid = || ClientError::InvalidKeyComponent {
            field: "session_id",
        };
        let err: AppError = invalid().into();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
        let err: AppError = ArtifactsCrudError::RedisClient(invalid()).into();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
        let err: AppError = ClientError::CrossSlot.into();
        assert_eq!(err.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn syncflow_response_errors_are_bad_gateway() {
        let err: AppError = SyncFlowError::MissingServerUrl("s1".to_string()).into();
        assert_eq!(err.status(), StatusCode::BAD_GATEWAY);
    }

    #[test]
    fn queue_errors_are_internal() {
        let err: AppError = QueueError::Closed.into();
        assert_eq!(err.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn syncflow_errors_convert_with_question_mark() {
        fn convert(r: Result<(), SyncFlowError>) -> Result<(), AppError> {
            Ok(r?)
        }
        let err = convert(Err(SyncFlowError::MissingNotificationBinding("x"))).unwrap_err();
        assert!(matches!(err, AppError::SyncFlow(_)));
    }

    #[tokio::test]
    async fn server_errors_hide_details() {
        let err: AppError = QueueError::Backend("redis://secret-host".to_string()).into();
        let response = err.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = String::from_utf8_lossy(&body);
        assert!(!body.contains("secret-host"), "leaked details: {body}");
    }
}
