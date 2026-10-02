use syncflow_client::ProjectClient;
use syncflow_shared::{
    device_models::DeviceRegisterRequest, project_models::ProjectSessionResponse,
};

use crate::common::SyncFlowConfig;
use crate::syncflow::SyncFlowError;

impl From<&SyncFlowConfig> for ProjectClient {
    fn from(config: &SyncFlowConfig) -> Self {
        Self::new(
            &config.server_url,
            &config.project_id,
            &config.api_key,
            &config.api_secret,
        )
    }
}

/// Where new-session notifications for a registered device are published.
#[derive(Debug, Clone)]
pub struct SessionNotificationBinding {
    pub exchange_name: String,
    pub binding_key: String,
}

#[derive(Debug, Clone)]
pub struct DeviceRegistration {
    pub id: String,
    pub name: String,
    pub group: String,
    pub notifications: SessionNotificationBinding,
}

/// Registers this service as a SyncFlow device so it receives new-session notifications.
pub async fn register_device(
    client: &ProjectClient,
    config: &SyncFlowConfig,
) -> Result<DeviceRegistration, SyncFlowError> {
    let device = client
        .register_device(&DeviceRegisterRequest {
            name: config.device_name.clone(),
            group: config.device_group.clone(),
            comments: config.device_comments.clone(),
        })
        .await?;

    let exchange_name = device.session_notification_exchange_name.ok_or(
        SyncFlowError::MissingNotificationBinding("session_notification_exchange_name"),
    )?;
    let binding_key = device.session_notification_binding_key.ok_or(
        SyncFlowError::MissingNotificationBinding("session_notification_binding_key"),
    )?;

    Ok(DeviceRegistration {
        id: device.id,
        name: device.name,
        group: device.group,
        notifications: SessionNotificationBinding {
            exchange_name,
            binding_key,
        },
    })
}

/// Deregisters this service as a SyncFlow device so it no longer receives new-session notifications.
pub async fn deregister_device(
    client: &ProjectClient,
    device_id: &str,
) -> Result<(), SyncFlowError> {
    client.delete_device(device_id).await?;
    Ok(())
}

/// Fetches a session's details from the SyncFlow project API.
pub async fn get_session_details(
    client: &ProjectClient,
    session_id: &str,
) -> Result<ProjectSessionResponse, SyncFlowError> {
    Ok(client.get_session(session_id).await?)
}
