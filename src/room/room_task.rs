use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;
use tracing_subscriber::{EnvFilter, fmt};

use crate::{
    common::{ArtifactsCrud, NewSyncFlowSession, RedisArtifactHandler, RedisConfig},
    livekit::{LivekitRoomRunner, RoomOutcome, RoomRunner},
    redis::RedisClient,
};

/// Entry point for room task mode. Reads session from environment variables,
/// connects to LiveKit, and runs until disconnected or SIGTERM.
pub async fn run() -> i32 {
    // Initialize logging for the child process
    // Output to stdout so parent can capture and forward it
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .with_ansi(false) // No ANSI colors when output is piped
        .init();

    let session_id = std::env::var("SESSION_ID").expect("SESSION_ID required");
    tracing::info!(session_id = %session_id, "room task starting");

    let session = NewSyncFlowSession {
        session_id,
        livekit_server_url: std::env::var("LIVEKIT_URL").expect("LIVEKIT_URL required"),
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

    // Create Redis handler from environment variables (REDIS_HOST, REDIS_PORT, etc.)
    let redis_config = match RedisConfig::from_env() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!(error = %e, "failed to load Redis config from environment");
            return 1;
        }
    };
    let redis_client = match RedisClient::new_from_config(&redis_config).await {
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
