use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

use crate::{
    common::{AppConfig, ArtifactsCrud, RedisArtifactHandler, SessionCrud, SessionStatus},
    livekit::{LivekitRoomRunner, RoomOutcome, RoomRunner},
    redis::{ClientError, RedisClient, SessionStream},
    syncflow::SyncFlowTokenProvider,
};

/// Generate a unique worker ID for this consumer.
fn generate_worker_id() -> String {
    format!("stream-worker-{}", &uuid::Uuid::new_v4().to_string()[..8])
}

/// Entry point for stream worker mode.
///
/// Long-lived worker that:
/// 1. Claims sessions from Redis Stream
/// 2. Issues LiveKit tokens via SyncFlow API
/// 3. Processes artifacts until room disconnects
/// 4. Acknowledges the message and loops
///
/// Runs until SIGTERM or all sessions are processed.
pub async fn run(config: &AppConfig) -> i32 {
    let worker_id = generate_worker_id();
    tracing::info!(worker_id = %worker_id, "stream worker starting");

    // Initialize Redis connection with longer timeout for blocking operations
    // Timeout must be longer than block_timeout_ms to allow XREADGROUP BLOCK to complete
    let response_timeout = Duration::from_millis(config.stream.block_timeout_ms + 5000);
    let redis_client = match RedisClient::new_from_config_with_timeout(
        &config.redis,
        Some(response_timeout),
    )
    .await
    {
        Ok(client) => client,
        Err(e) => {
            tracing::error!(error = %e, "failed to connect to Redis");
            return 1;
        }
    };

    // Create session stream
    let mut stream = SessionStream::new(redis_client.clone(), &config.stream, worker_id.clone());

    tracing::info!(
        stream_key = %config.stream.stream_key,
        consumer_group = %config.stream.consumer_group,
        consumer_name = %worker_id,
        "connecting to session stream"
    );

    // Ensure consumer group exists
    if let Err(e) = stream.ensure_group().await {
        tracing::error!(error = %e, "failed to create consumer group");
        return 1;
    }

    // Check stream state with diagnostics
    match stream.diagnostics().await {
        Ok(diag) => {
            tracing::info!(
                stream_key = %diag.stream_key,
                group_name = %diag.group_name,
                stream_length = diag.stream_length,
                group_exists = diag.group_exists,
                last_delivered_id = %diag.last_delivered_id,
                consumers_count = diag.consumers_count,
                group_pending = diag.group_pending,
                "stream diagnostics"
            );
            if !diag.group_exists {
                tracing::error!("consumer group does not exist!");
            }
            if diag.stream_length > 0 && diag.last_delivered_id == "0-0" {
                tracing::info!(
                    "stream has {} messages, group starting from 0-0 - all should be available",
                    diag.stream_length
                );
            }
        }
        Err(e) => tracing::warn!(error = %e, "failed to get stream diagnostics"),
    }

    let token_provider = SyncFlowTokenProvider::from(&config.syncflow);

    // Create session and artifacts CRUD
    let session_crud = SessionCrud::new(redis_client.clone());
    let artifacts_crud = ArtifactsCrud::new(redis_client);
    let handler = RedisArtifactHandler::new(artifacts_crud);

    // Get topics from environment or config
    let topics = std::env::var("ROOM_TOPICS")
        .unwrap_or_else(|_| config.syncflow.topics.join(","))
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();

    // Setup cancellation
    let cancel = CancellationToken::new();
    let cancel_clone = cancel.clone();
    tokio::spawn(async move {
        let mut sigterm = signal(SignalKind::terminate()).unwrap();
        let mut sigint = signal(SignalKind::interrupt()).unwrap();
        tokio::select! {
            _ = sigterm.recv() => {
                tracing::info!("received SIGTERM, initiating graceful shutdown");
            }
            _ = sigint.recv() => {
                tracing::info!("received SIGINT, initiating graceful shutdown");
            }
        }
        cancel_clone.cancel();
    });

    tracing::info!(
        worker_id = %worker_id,
        stream_key = %config.stream.stream_key,
        consumer_group = %config.stream.consumer_group,
        topics = ?topics,
        "stream worker ready, waiting for sessions"
    );

    // Main loop: claim sessions and process them
    loop {
        // Check for shutdown
        if cancel.is_cancelled() {
            tracing::info!("shutdown signal received, exiting loop");
            break;
        }

        // Block waiting for a session
        let claimed = tokio::select! {
            _ = cancel.cancelled() => {
                tracing::info!("shutdown during wait");
                break;
            }
            result = stream.claim_one(config.stream.block_timeout_ms) => result
        };

        let claimed = match claimed {
            Ok(Some(c)) => c,
            Ok(None) => {
                // Timeout, no sessions - loop and wait again
                // Worker stays WARM, ready for next session
                continue;
            }
            Err(e) => {
                match e {
                    ClientError::Redis(ref e) if e.is_timeout() => {
                        tracing::debug!(error = %e, "timeout while claiming session, retrying");
                    }
                    ClientError::Redis(e) => {
                        tracing::error!(error = %e, "failed to claim session, retrying");
                    }
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
        };

        let session_id = claimed.session.session_id.clone();
        let message_id = claimed.message_id.clone();

        tracing::info!(
            session_id = %session_id,
            message_id = %message_id,
            "claimed session from stream"
        );

        // Update session status to Launching
        if let Err(e) = session_crud
            .update_status(&session_id, SessionStatus::Launching)
            .await
        {
            tracing::warn!(
                session_id = %session_id,
                error = %e,
                "failed to update session status to launching"
            );
        }

        // Issue token for this session
        let livekit_session = match token_provider.issue_for_stream(&claimed.session).await {
            Ok(s) => s,
            Err(e) => {
                tracing::error!(
                    session_id = %session_id,
                    error = %e,
                    "failed to issue token"
                );
                // Mark as failed and ack
                let _ = session_crud.session_stopped(&session_id, true).await;
                if let Err(e) = stream.ack(&message_id).await {
                    tracing::error!(error = %e, "failed to ack failed session");
                }
                continue;
            }
        };

        // Update to running
        if let Err(e) = session_crud.session_running(&session_id).await {
            tracing::warn!(
                session_id = %session_id,
                error = %e,
                "failed to update session status to running"
            );
        }

        // Process the session
        let room_cancel = cancel.child_token();
        let runner = LivekitRoomRunner::new(topics.clone(), handler.clone());
        let outcome = runner.run(livekit_session, room_cancel).await;

        tracing::info!(
            session_id = %session_id,
            ?outcome,
            "session completed"
        );

        // Update session status based on outcome
        let failed = matches!(outcome, RoomOutcome::Failed);
        if let Err(e) = session_crud.session_stopped(&session_id, failed).await {
            tracing::error!(
                session_id = %session_id,
                error = %e,
                "failed to update session status to stopped"
            );
        }

        // Acknowledge the message
        if let Err(e) = stream.ack(&message_id).await {
            tracing::error!(
                message_id = %message_id,
                error = %e,
                "failed to ack message"
            );
        }

        // Loop back to wait for next session
    }

    tracing::info!(worker_id = %worker_id, "stream worker stopped");
    0
}
