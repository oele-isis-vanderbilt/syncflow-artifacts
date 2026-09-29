use crate::redis::RedisClient;

pub struct ArtifactsWriter {
    // Add fields for the artifacts writer
    redis_client: &'static RedisClient,
}
