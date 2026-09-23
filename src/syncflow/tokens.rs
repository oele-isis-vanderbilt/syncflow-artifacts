use std::future::Future;

use syncflow_client::{ProjectClient, ProjectClientError};
use syncflow_shared::{
    device_models::NewSessionMessage,
    livekit_models::{TokenRequest, VideoGrantsWrapper},
};
use thiserror::Error;

use crate::common::NewSyncFlowSession;

#[derive(Debug, Error)]
pub enum TokenError {
    #[error(transparent)]
    ProjectClient(#[from] ProjectClientError),

    #[error("Token response for session {0} has no LiveKit server URL")]
    MissingServerUrl(String),
}

/// Turns a new-session notification into everything needed to join that session's room.
///
/// The session listener only knows about this trait, so how join credentials are obtained
/// (SyncFlow API, a local LiveKit key, a fake in tests) can change without touching it.
pub trait SessionTokenProvider: Send + Sync + 'static {
    fn issue(
        &self,
        message: &NewSessionMessage,
    ) -> impl Future<Output = Result<NewSyncFlowSession, TokenError>> + Send;
}

/// Issues hidden, subscribe-only join tokens through the SyncFlow project API.
#[derive(Debug, Clone)]
pub struct SyncFlowTokenProvider {
    client: ProjectClient,
    identity: String,
    display_name: String,
}

impl SyncFlowTokenProvider {
    pub fn new(client: &ProjectClient, identity: String, display_name: String) -> Self {
        Self {
            client: client.clone(),
            identity,
            display_name,
        }
    }
}

impl SessionTokenProvider for SyncFlowTokenProvider {
    async fn issue(&self, message: &NewSessionMessage) -> Result<NewSyncFlowSession, TokenError> {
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
            .ok_or_else(|| TokenError::MissingServerUrl(message.session_id.clone()))?;

        Ok(NewSyncFlowSession {
            join_token: token.token,
            livekit_server_url,
            session_id: message.session_id.clone(),
            participant_id: self.identity.clone(),
            participant_name: Some(self.display_name.clone()),
        })
    }
}
