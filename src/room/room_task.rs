use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

use crate::{
    common::{ArtifactsCrud, NewSyncFlowSession, RedisArtifactHandler, RedisConfig},
    livekit::{LivekitRoomRunner, RoomOutcome, RoomRunner},
    redis::RedisClient,
};

/// Entry point for room task mode. Reads session from environment variables and
/// writes Artifacts to the Redis in `redis_config`;
/// runs until the room disconnects or SIGTERM.
pub async fn run(redis_config: &RedisConfig) -> i32 {
    // Logging is initialized by main before dispatching to room mode.
    let session_id = std::env::var("SESSION_ID").expect("SESSION_ID required");
    tracing::info!(session_id = %session_id, "room task starting");

    let session = NewSyncFlowSession {
        session_id,
        livekit_server_url: std::env::var("LIVEKIT_URL").expect("LIVEKIT_URL required"),
        livekit_room_name: std::env::var("LIVEKIT_ROOM").expect("LIVEKIT_ROOM required"),
        join_token: std::env::var("LIVEKIT_TOKEN").expect("LIVEKIT_TOKEN required"),
        participant_id: std::env::var("PARTICIPANT_ID").expect("PARTICIPANT_ID required"),
        participant_name: std::env::var("PARTICIPANT_NAME")
            .ok()
            .filter(|s| !s.is_empty()),
    };

    let topics = std::env::var("ROOM_TOPICS")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();

    let redis_client = match RedisClient::new_from_config(redis_config).await {
        Ok(client) => client,
        Err(e) => {
            tracing::error!(error = %e, "failed to connect to Redis");
            return 1;
        }
    };
    let artifacts_crud = ArtifactsCrud::new(redis_client);
    let handler = RedisArtifactHandler::new(artifacts_crud);

    let cancel = CancellationToken::new();
    let cancel_clone = cancel.clone();
    tokio::spawn(async move {
        let mut sigterm = signal(SignalKind::terminate()).unwrap();
        sigterm.recv().await;
        tracing::info!("received SIGTERM, initiating graceful shutdown");
        cancel_clone.cancel();
    });

    let runner = LivekitRoomRunner::new(topics, handler);
    let outcome = runner.run(session, cancel).await;

    tracing::info!(?outcome, "room task finished");

    match outcome {
        RoomOutcome::Ended | RoomOutcome::Canceled => 0,
        RoomOutcome::Failed => 1,
    }
}
