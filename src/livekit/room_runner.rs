use crate::common::NewSyncFlowSession;
use serde::{Deserialize, Serialize};
use std::future::Future;
use tokio_util::sync::CancellationToken;

use livekit::Room;
use livekit::prelude::RoomEvent;

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub enum RoomOutcome {
    Ended,
    Canceled,
    Failed,
}

pub trait RoomRunner: Send + Sync + 'static {
    fn run(
        &self,
        session: NewSyncFlowSession,
        cancel: CancellationToken,
    ) -> impl Future<Output = RoomOutcome> + Send;
}

pub struct LivekitRoomRunner {
    pub topics: Vec<String>,
    // artifacts_writer:
}

impl LivekitRoomRunner {}

impl RoomRunner for LivekitRoomRunner {
    async fn run(&self, session: NewSyncFlowSession, cancel: CancellationToken) -> RoomOutcome {
        // Implement the logic to run the room using LiveKit here.
        // This is a placeholder implementation.
        let (room, mut room_events) =
            match Room::connect(&session.livekit_server_url, &session.join_token, {
                Default::default()
            })
            .await
            {
                Ok(connected) => connected,
                Err(e) => {
                    tracing::error!(error = %e, "failed to connect to room");
                    return RoomOutcome::Failed;
                }
            };
        tracing::info!("connected to room");

        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    let _ = room.close().await;
                    return RoomOutcome::Canceled;
                }
                event = room_events.recv() => {
                    if let Some(event) = event {
                        match event {
                            RoomEvent::DataReceived { participant, payload, kind: _, topic } => {
                                tracing::info!(
                                    participant = ?participant.as_ref().map(|p| p.identity()),
                                    ?topic,
                                    payload_len = payload.len(),
                                    stringified_payload = std::str::from_utf8(&payload).ok(),
                                    "data received"
                                );
                                // ToDo: Cast the payload to appropriate type and write to artifacts_writer with the topic and other metadata.
                            }
                            RoomEvent::Disconnected { reason } => {
                                tracing::info!(?reason, "disconnected from room");
                                return RoomOutcome::Ended;
                            },
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}
