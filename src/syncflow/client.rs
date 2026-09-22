use syncflow_client::ProjectClient;

use crate::common::SyncFlowConfig;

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
