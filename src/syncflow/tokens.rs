use std::future::Future;

use crate::common::{NewSyncFlowSession, SyncFlowConfig};
use crate::redis::StreamSessionMessage;
use crate::syncflow::SyncFlowError;
use syncflow_client::ProjectClient;
use syncflow_shared::{
    device_models::NewSessionMessage,
    livekit_models::{TokenRequest, VideoGrantsWrapper},
};

/// Turns a new-session notification into everything needed to join that session's room.
///
/// The session listener only knows about this trait, so how join credentials are obtained
/// (SyncFlow API, a local LiveKit key, a fake in tests) can change without touching it.
pub trait SessionTokenProvider: Send + Sync + 'static {
    fn issue(
        &self,
        message: &NewSessionMessage,
    ) -> impl Future<Output = Result<NewSyncFlowSession, SyncFlowError>> + Send;
}

/// Issues hidden, subscribe-only join tokens through the SyncFlow project API.
#[derive(Debug, Clone)]
pub struct SyncFlowTokenProvider {
    client: ProjectClient,
    identity: String,
    display_name: String,
}

impl From<&SyncFlowConfig> for SyncFlowTokenProvider {
    fn from(config: &SyncFlowConfig) -> Self {
        Self::new(
            &ProjectClient::from(config),
            config.participant_identity.clone(),
            config.participant_name.clone(),
        )
    }
}

impl SyncFlowTokenProvider {
    pub fn new(client: &ProjectClient, identity: String, display_name: String) -> Self {
        Self {
            client: client.clone(),
            identity,
            display_name,
        }
    }

    /// Create a token provider from environment variables.
    ///
    /// Required environment variables:
    /// - `SYNCFLOW_SERVER_URL`: SyncFlow API server URL
    /// - `SYNCFLOW_PROJECT_ID`: Project ID
    /// - `SYNCFLOW_API_KEY`: API key
    /// - `SYNCFLOW_API_SECRET`: API secret
    /// - `SYNCFLOW_PARTICIPANT_IDENTITY`: Participant identity for LiveKit room
    ///
    /// Optional environment variables:
    /// - `SYNCFLOW_PARTICIPANT_NAME`: Participant display name (default: identity)
    pub fn from_env() -> Result<Self, SyncFlowError> {
        let server_url = std::env::var("SYNCFLOW_SERVER_URL")
            .map_err(|_| SyncFlowError::MissingEnvVar("SYNCFLOW_SERVER_URL"))?;
        let project_id = std::env::var("SYNCFLOW_PROJECT_ID")
            .map_err(|_| SyncFlowError::MissingEnvVar("SYNCFLOW_PROJECT_ID"))?;
        let api_key = std::env::var("SYNCFLOW_API_KEY")
            .map_err(|_| SyncFlowError::MissingEnvVar("SYNCFLOW_API_KEY"))?;
        let api_secret = std::env::var("SYNCFLOW_API_SECRET")
            .map_err(|_| SyncFlowError::MissingEnvVar("SYNCFLOW_API_SECRET"))?;
        let identity = std::env::var("SYNCFLOW_PARTICIPANT_IDENTITY")
            .map_err(|_| SyncFlowError::MissingEnvVar("SYNCFLOW_PARTICIPANT_IDENTITY"))?;

        let display_name =
            std::env::var("SYNCFLOW_PARTICIPANT_NAME").unwrap_or_else(|_| identity.clone());

        let client = ProjectClient::new(&server_url, &project_id, &api_key, &api_secret);

        Ok(Self {
            client,
            identity,
            display_name,
        })
    }

    /// Issue a join token for a session from a stream message.
    ///
    /// Used by stream workers that claim sessions from Redis Streams.
    pub async fn issue_for_stream(
        &self,
        message: &StreamSessionMessage,
    ) -> Result<NewSyncFlowSession, SyncFlowError> {
        let token = self
            .client
            .generate_session_token(
                &message.session_id,
                &TokenRequest {
                    identity: self.identity.clone(),
                    name: Some(self.display_name.clone()),
                    video_grants: VideoGrantsWrapper {
                        room: message.session_name.clone(),
                        room_create: false,
                        room_join: true,
                        can_publish: false,
                        can_subscribe: true,
                        hidden: true,
                        ..Default::default()
                    },
                },
            )
            .await?;

        let livekit_server_url = token
            .livekit_server_url
            .ok_or_else(|| SyncFlowError::MissingServerUrl(message.session_id.clone()))?;
        tracing::debug!(
            session_id = %message.session_id,
            livekit_server_url = %livekit_server_url,
            token = %token.token,
            "issued join token for session"
        );

        Ok(NewSyncFlowSession {
            join_token: token.token,
            livekit_server_url,
            livekit_room_name: message.session_name.clone(),
            session_id: message.session_id.clone(),
            participant_id: self.identity.clone(),
            participant_name: Some(self.display_name.clone()),
        })
    }
}

impl SessionTokenProvider for SyncFlowTokenProvider {
    async fn issue(
        &self,
        message: &NewSessionMessage,
    ) -> Result<NewSyncFlowSession, SyncFlowError> {
        let token = self
            .client
            .generate_session_token(
                &message.session_id,
                &TokenRequest {
                    identity: self.identity.clone(),
                    name: Some(self.display_name.clone()),
                    video_grants: VideoGrantsWrapper {
                        room: message.session_name.clone(),
                        room_create: false,
                        room_join: true,
                        can_publish: false,
                        can_subscribe: true,
                        hidden: true,
                        ..Default::default()
                    },
                },
            )
            .await?;

        let livekit_server_url = token
            .livekit_server_url
            .ok_or_else(|| SyncFlowError::MissingServerUrl(message.session_id.clone()))?;

        Ok(NewSyncFlowSession {
            join_token: token.token,
            livekit_server_url,
            livekit_room_name: message.session_name.clone(),
            session_id: message.session_id.clone(),
            participant_id: self.identity.clone(),
            participant_name: Some(self.display_name.clone()),
        })
    }
}
