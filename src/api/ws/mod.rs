//! WebSocket artifact queries (`GET /api/artifacts/ws`).
//!
//! Each text frame is a `WsArtifactRequest`. Requests go into a bounded per-connection
//! queue; each one waits its delay (measured from receipt), runs the same query as
//! `POST /api/artifacts`, and is answered with a `WsServerMessage` carrying its
//! `packet_id`. Requests run concurrently, so replies can arrive out of order.
//! The server pings every `ping_interval_seconds` so idle connections survive proxies.

pub mod keepalive;
pub mod protocol;

use std::{sync::Arc, time::Duration};

use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::Response,
};
use futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore, mpsc},
    task::JoinSet,
    time::Instant,
};
use tokio_util::sync::CancellationToken;

use crate::{
    api::{AppState, artifacts::fetch_artifacts, monitor::ClientIp},
    common::WebSocketConfig,
    error::AppError,
    monitor::{RequestOrigin, Transport},
};
use keepalive::PingTimer;
use protocol::{WsArtifactRequest, WsServerMessage};
use uuid::Uuid;

/// A parsed request waiting in the connection's queue.
struct QueuedRequest {
    message: WsArtifactRequest,
    received_at: Instant,
}

/// Upgrades the connection and serves artifact queries over it.
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
) -> Response {
    let origin = RequestOrigin {
        transport: Transport::Ws,
        client_ip,
        connection_id: Some(Uuid::new_v4()),
        packet_id: None,
        delay_ms: None,
    };
    ws.on_upgrade(move |socket| handle_socket(socket, state, origin))
}

/// Delay to apply to a request: its override or the default, capped at `max_delay_ms`.
pub fn effective_delay(requested_ms: Option<u64>, config: &WebSocketConfig) -> Duration {
    Duration::from_millis(
        requested_ms
            .unwrap_or(config.delay_ms)
            .min(config.max_delay_ms),
    )
}

/// Serves one connection; `origin` identifies it in recorded query events.
async fn handle_socket(socket: WebSocket, state: AppState, origin: RequestOrigin) {
    let config = state.ws_config.clone();
    let cancel = CancellationToken::new();
    let (sink, stream) = socket.split();
    let (request_tx, request_rx) = mpsc::channel(config.queue_capacity.get());
    let (out_tx, out_rx) = mpsc::channel(config.queue_capacity.get());

    tracing::info!(connection_id = ?origin.connection_id, "websocket connected");
    let pings = PingTimer::new(config.ping_interval_seconds);
    let writer = tokio::spawn(write_loop(sink, out_rx, pings, cancel.clone()));
    let dispatcher = tokio::spawn(dispatch_loop(
        state,
        origin,
        request_rx,
        out_tx.clone(),
        cancel.clone(),
    ));

    read_loop(stream, request_tx, out_tx, cancel.clone()).await;
    // The client is gone or the writer failed: stop pending jobs, nobody can receive them.
    cancel.cancel();
    for (task, result) in [("dispatcher", dispatcher.await), ("writer", writer.await)] {
        if let Err(e) = result {
            tracing::error!(task, error = %e, "websocket task panicked");
        }
    }
    tracing::info!("websocket disconnected");
}

/// Reads frames, queues valid requests and answers bad ones directly.
async fn read_loop(
    mut stream: SplitStream<WebSocket>,
    request_tx: mpsc::Sender<QueuedRequest>,
    out_tx: mpsc::Sender<WsServerMessage>,
    cancel: CancellationToken,
) {
    loop {
        let frame = tokio::select! {
            _ = cancel.cancelled() => return,
            frame = stream.next() => frame,
        };
        let text = match frame {
            Some(Ok(Message::Text(text))) => text,
            // axum answers pings itself.
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
            Some(Ok(Message::Binary(_))) => {
                let err = AppError::InvalidWsMessage(serde::de::Error::custom(
                    "binary frames are not supported; send JSON text",
                ));
                if !reply(&out_tx, &cancel, WsServerMessage::from_error(None, &err)).await {
                    return;
                }
                continue;
            }
            Some(Ok(Message::Close(_))) | None => return,
            Some(Err(e)) => {
                tracing::debug!(error = %e, "websocket read failed");
                return;
            }
        };

        let received_at = Instant::now();
        let message = match WsArtifactRequest::parse(&text) {
            Ok(message) => message,
            Err(invalid) => {
                tracing::debug!(packet_id = ?invalid.packet_id, error = %invalid.error, "invalid websocket message");
                if !reply(
                    &out_tx,
                    &cancel,
                    WsServerMessage::from_error(invalid.packet_id, &invalid.error),
                )
                .await
                {
                    return;
                }
                continue;
            }
        };

        let packet_id = message.packet_id;
        match request_tx.try_send(QueuedRequest {
            message,
            received_at,
        }) {
            Ok(()) => {}
            Err(mpsc::error::TrySendError::Full(_)) => {
                tracing::warn!(%packet_id, "websocket request queue full");
                let err = AppError::WsQueueFull;
                if !reply(
                    &out_tx,
                    &cancel,
                    WsServerMessage::from_error(Some(packet_id), &err),
                )
                .await
                {
                    return;
                }
            }
            Err(mpsc::error::TrySendError::Closed(_)) => return,
        }
    }
}

/// Starts a job per queued request, at most `max_in_flight` at a time.
async fn dispatch_loop(
    state: AppState,
    origin: RequestOrigin,
    mut request_rx: mpsc::Receiver<QueuedRequest>,
    out_tx: mpsc::Sender<WsServerMessage>,
    cancel: CancellationToken,
) {
    let semaphore = Arc::new(Semaphore::new(state.ws_config.max_in_flight.get()));
    let mut jobs = JoinSet::new();
    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            Some(joined) = jobs.join_next(), if !jobs.is_empty() => {
                if let Err(e) = joined {
                    tracing::error!(error = %e, "websocket job panicked");
                }
            }
            request = request_rx.recv() => {
                let Some(request) = request else { break };
                let permit = tokio::select! {
                    _ = cancel.cancelled() => break,
                    permit = semaphore.clone().acquire_owned() => permit,
                };
                // The semaphore is never closed, so this only fails if that changes.
                let Ok(permit) = permit else { break };
                jobs.spawn(run_job(
                    state.clone(),
                    origin.clone(),
                    request,
                    out_tx.clone(),
                    cancel.clone(),
                    permit,
                ));
            }
        }
    }
    jobs.shutdown().await;
}

/// Waits out the request's delay, queries Redis and sends the reply.
async fn run_job(
    state: AppState,
    mut origin: RequestOrigin,
    request: QueuedRequest,
    out_tx: mpsc::Sender<WsServerMessage>,
    cancel: CancellationToken,
    _permit: OwnedSemaphorePermit,
) {
    let QueuedRequest {
        message,
        received_at,
    } = request;
    let packet_id = message.packet_id;
    let delay = effective_delay(message.delay_ms, &state.ws_config);

    tokio::select! {
        _ = cancel.cancelled() => return,
        _ = tokio::time::sleep_until(received_at + delay) => {}
    }

    origin.packet_id = Some(packet_id);
    origin.delay_ms = Some(delay.as_millis() as u64);
    let result = tokio::select! {
        _ = cancel.cancelled() => return,
        result = fetch_artifacts(&state, &message.request, origin) => result,
    };
    let response = match result {
        Ok(artifacts) => {
            tracing::debug!(
                %packet_id,
                session_id = %message.request.session_id,
                participant_id = %message.request.participant_id,
                delay_ms = delay.as_millis() as u64,
                count = artifacts.len(),
                "websocket artifacts query served"
            );
            WsServerMessage::Artifacts {
                packet_id,
                artifacts,
            }
        }
        Err(err) => WsServerMessage::from_error(Some(packet_id), &err),
    };
    reply(&out_tx, &cancel, response).await;
}

/// Queues a reply for the writer; returns false once the connection is shutting down.
async fn reply(
    out_tx: &mpsc::Sender<WsServerMessage>,
    cancel: &CancellationToken,
    message: WsServerMessage,
) -> bool {
    tokio::select! {
        _ = cancel.cancelled() => false,
        sent = out_tx.send(message) => sent.is_ok(),
    }
}

/// Serializes replies and pings onto the socket; cancels the connection if the socket fails.
async fn write_loop(
    mut sink: SplitSink<WebSocket, Message>,
    mut out_rx: mpsc::Receiver<WsServerMessage>,
    mut pings: PingTimer,
    cancel: CancellationToken,
) {
    loop {
        let frame = tokio::select! {
            _ = cancel.cancelled() => break,
            _ = pings.tick() => keepalive::ping(),
            message = out_rx.recv() => {
                let Some(message) = message else { break };
                match serde_json::to_string(&message) {
                    Ok(text) => Message::Text(text.into()),
                    Err(e) => {
                        tracing::error!(error = %e, "failed to serialize websocket reply");
                        continue;
                    }
                }
            }
        };
        if let Err(e) = sink.send(frame).await {
            tracing::debug!(error = %e, "websocket write failed");
            cancel.cancel();
            break;
        }
    }
    // Best effort: the peer may already be gone, and there is nothing left to report to.
    let _ = sink.close().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_uses_default_override_and_cap() {
        let config = WebSocketConfig {
            delay_ms: 250,
            max_delay_ms: 1_000,
            ..WebSocketConfig::default()
        };
        assert_eq!(effective_delay(None, &config), Duration::from_millis(250));
        assert_eq!(effective_delay(Some(0), &config), Duration::ZERO);
        assert_eq!(
            effective_delay(Some(600), &config),
            Duration::from_millis(600)
        );
        assert_eq!(
            effective_delay(Some(60_000), &config),
            Duration::from_millis(1_000)
        );
    }
}
