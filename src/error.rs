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
use crate::seed::SeedError;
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

    #[error("Invalid WebSocket message: {0}")]
    InvalidWsMessage(serde_json::Error),

    #[error("Request queue is full, retry later")]
    WsQueueFull,

    #[error("No active session")]
    NoActiveSession,

    #[error("Query mirroring is disabled")]
    MonitorDisabled,

    #[error(transparent)]
    Seed(#[from] SeedError),
}

impl AppError {
    /// HTTP status for this error when it is returned from an API handler.
    pub fn status(&self) -> StatusCode {
        match self {
            AppError::Artifacts(ArtifactsCrudError::MissingField(_))
            | AppError::Redis(ClientError::InvalidKeyComponent { .. })
            | AppError::Artifacts(ArtifactsCrudError::RedisClient(
                ClientError::InvalidKeyComponent { .. },
            ))
            | AppError::InvalidWsMessage(_) => StatusCode::BAD_REQUEST,
            AppError::WsQueueFull => StatusCode::TOO_MANY_REQUESTS,
            AppError::NoActiveSession | AppError::MonitorDisabled => StatusCode::NOT_FOUND,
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
            | AppError::Launch(_)
            | AppError::Seed(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Message safe to send to a client; server and upstream errors are logged instead.
    pub fn public_message(&self) -> String {
        let status = self.status();
        if status.is_server_error() {
            tracing::error!(status = status.as_u16(), error = %self, "request failed");
        }
        self.safe_message()
    }

    /// Same text as `public_message`, without logging; for recording an error already reported.
    pub fn safe_message(&self) -> String {
        let status = self.status();
        // Client errors explain themselves; server and upstream errors are kept out of
        // the response, since their messages can carry hosts or URLs.
        if status.is_server_error() {
            status
                .canonical_reason()
                .unwrap_or("Internal Server Error")
                .to_string()
        } else {
            self.to_string()
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status();
        let message = self.public_message();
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

    #[test]
    fn ws_errors_map_to_client_statuses() {
        let parse_err = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        assert_eq!(
            AppError::InvalidWsMessage(parse_err).status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::WsQueueFull.status(),
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[test]
    fn no_active_session_is_not_found() {
        assert_eq!(AppError::NoActiveSession.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            AppError::NoActiveSession.public_message(),
            "No active session"
        );
    }

    #[test]
    fn monitor_disabled_is_not_found() {
        assert_eq!(AppError::MonitorDisabled.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn safe_message_matches_public_message() {
        let err: AppError = QueueError::Backend("redis://secret-host".to_string()).into();
        assert_eq!(err.safe_message(), err.public_message());
        assert_eq!(
            AppError::NoActiveSession.safe_message(),
            AppError::NoActiveSession.public_message()
        );
    }

    #[test]
    fn public_message_hides_server_details() {
        let err: AppError = QueueError::Backend("redis://secret-host".to_string()).into();
        assert_eq!(err.public_message(), "Internal Server Error");
        assert!(AppError::WsQueueFull.public_message().contains("queue"));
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
