//! Query traffic mirror (`GET /api/monitor/ws?session_id=S`).
//!
//! Streams every artifact query recorded for the session, from any replica, as
//! `MonitorMessage` frames. Live only: queries from before the connection are not sent.
//! A client that falls more than `broadcast_capacity` messages behind gets a `lagged`
//! frame with the number skipped, and the stream continues. The server pings every
//! `websocket.ping_interval_seconds` so a quiet session's socket survives proxies.

use std::{convert::Infallible, net::IpAddr, net::SocketAddr};

use axum::{
    extract::{
        ConnectInfo, FromRequestParts, Query, State, WebSocketUpgrade,
        ws::{Message, Utf8Bytes, WebSocket},
    },
    http::request::Parts,
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio_util::sync::CancellationToken;

use crate::{
    api::{
        AppState,
        ws::keepalive::{self, PingTimer},
    },
    error::AppError,
    monitor::{MonitorMessage, client_ip},
};

/// The requesting client's IP (see `monitor::client_ip`).
pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0);
        let trust = state.monitor.config().trust_forwarded_for;
        Ok(ClientIp(client_ip(peer, &parts.headers, trust)))
    }
}

/// Query string of the mirror endpoint.
#[derive(Debug, Deserialize)]
pub struct MonitorQuery {
    pub session_id: String,
}

/// Subscribes to the session's mirror, then upgrades. Subscribing first means queries
/// recorded during the handshake are delivered, and Redis errors return a plain HTTP error.
pub async fn monitor_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<MonitorQuery>,
) -> Result<Response, AppError> {
    if !state.monitor.config().enabled {
        return Err(AppError::MonitorDisabled);
    }
    let receiver = state.monitor.hub().subscribe(&query.session_id).await?;
    let cancel = state.monitor.hub().shutdown_token();
    let pings = PingTimer::new(state.ws_config.ping_interval_seconds);
    let session_id = query.session_id;
    Ok(ws.on_upgrade(move |socket| mirror(socket, receiver, pings, cancel, session_id)))
}

/// Forwards broadcast frames until the client leaves, the follower stops or the server shuts down.
async fn mirror(
    socket: WebSocket,
    mut receiver: broadcast::Receiver<Utf8Bytes>,
    mut pings: PingTimer,
    cancel: CancellationToken,
    session_id: String,
) {
    let (mut sink, mut stream) = socket.split();
    tracing::info!(session_id, "monitor client connected");
    loop {
        let frame = tokio::select! {
            _ = cancel.cancelled() => break,
            _ = pings.tick() => keepalive::ping(),
            incoming = stream.next() => match incoming {
                // Clients only send pongs and their own pings; axum answers pings while we read.
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => continue,
            },
            received = receiver.recv() => match received {
                Ok(text) => Message::Text(text),
                Err(RecvError::Lagged(missed)) => {
                    tracing::debug!(session_id, missed, "monitor client lagged");
                    match lagged_frame(missed) {
                        Some(text) => Message::Text(text),
                        None => continue,
                    }
                }
                Err(RecvError::Closed) => break,
            },
        };
        if sink.send(frame).await.is_err() {
            break;
        }
    }
    // Best effort: the client may already be gone.
    let _ = sink.close().await;
    tracing::info!(session_id, "monitor client disconnected");
}

/// The `lagged` frame for a client that skipped `missed` messages.
fn lagged_frame(missed: u64) -> Option<Utf8Bytes> {
    // Serializing this fixed shape cannot fail in practice; skip the frame if it does.
    serde_json::to_string(&MonitorMessage::Lagged { missed })
        .ok()
        .map(Utf8Bytes::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lagged_frame_reports_missed_count() {
        let frame = lagged_frame(7).unwrap();
        let value: serde_json::Value = serde_json::from_str(frame.as_str()).unwrap();
        assert_eq!(value, serde_json::json!({ "type": "lagged", "missed": 7 }));
    }
}
