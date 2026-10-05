use crate::common::{Artifact, ArtifactsCrud, ArtifactsCrudError};
use std::future::Future;

pub trait ArtifactHandler: Send + Sync + 'static {
    fn handle(
        &self,
        artifact: Artifact,
    ) -> impl Future<Output = Result<(), ArtifactsCrudError>> + Send;
}

#[derive(Clone)]
pub struct RedisArtifactHandler {
    artifacts_crud: ArtifactsCrud,
}

impl RedisArtifactHandler {
    pub fn new(artifacts_crud: ArtifactsCrud) -> Self {
        Self { artifacts_crud }
    }
}

impl ArtifactHandler for RedisArtifactHandler {
    async fn handle(&self, artifact: Artifact) -> Result<(), ArtifactsCrudError> {
        self.artifacts_crud.store_artifact(&artifact).await?;
        Ok(())
    }
}
