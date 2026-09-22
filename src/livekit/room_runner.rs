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
            Room::connect(&session.livekit_server_url, &session.join_token, {
                Default::default()
            })
            .await
            .unwrap();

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
                                println!("Data received from participant {:?}: {:?} : {:?}", participant, payload, topic);
                                // ToDo: Cast the payload to appropriate type and write to artifacts_writer with the topic and other metadata.
                            }
                            RoomEvent::Disconnected { reason: _ } => {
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
