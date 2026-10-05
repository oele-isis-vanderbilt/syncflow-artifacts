use syncflow_client::ProjectClientError;
use thiserror::Error;

/// Errors from talking to the SyncFlow project API.
#[derive(Debug, Error)]
pub enum SyncFlowError {
    #[error(transparent)]
    Api(#[from] ProjectClientError),

    #[error("Device registration response is missing {0}")]
    MissingNotificationBinding(&'static str),

    #[error("Token response for session {0} has no LiveKit server URL")]
    MissingServerUrl(String),

    #[error("Missing required environment variable: {0}")]
    MissingEnvVar(&'static str),
}
