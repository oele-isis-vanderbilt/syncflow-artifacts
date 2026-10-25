//! Follows one session's event stream on this replica and broadcasts rebuilt events.

use std::{sync::Arc, time::Duration};

use axum::extract::ws::Utf8Bytes;

use super::{
    EVENT_FIELD,
    event::{ApiEvent, MonitorMessage},
    hub::{Frames, MonitorHub},
};
use crate::{
    common::Artifact,
    redis::{ClientError, RedisClient},
};

/// Entries read per `XREAD`.
const READ_COUNT: usize = 100;
/// Extra time over `block_ms` before a blocked read counts as failed.
const READ_TIMEOUT_MARGIN: Duration = Duration::from_secs(5);
const MIN_BACKOFF: Duration = Duration::from_millis(500);
const MAX_BACKOFF: Duration = Duration::from_secs(10);

/// Reads `key` after `last_id` until nobody on this replica is subscribed or the
/// server shuts down. Each event is rebuilt and serialized once for all subscribers.
pub(super) async fn run(
    hub: Arc<MonitorHub>,
    session_id: String,
    key: String,
    mut last_id: String,
    frames: Frames,
) {
    let block_ms = hub.config.block_ms;
    let mut backoff = MIN_BACKOFF;
    let mut redis: Option<RedisClient> = None;

    loop {
        // `XREAD BLOCK` holds its connection, so the follower opens its own rather than
        // stalling the shared one.
        let conn = match redis.as_mut() {
            Some(conn) => conn,
            None => {
                let timeout = Duration::from_millis(block_ms) + READ_TIMEOUT_MARGIN;
                let connected = tokio::select! {
                    _ = hub.cancel.cancelled() => break,
                    c = RedisClient::new_from_config_with_timeout(&hub.redis_config, Some(timeout)) => c,
                };
                match connected {
                    Ok(conn) => redis.insert(conn),
                    Err(error) => {
                        tracing::warn!(session_id, %error, "monitor follower failed to connect");
                        if !sleep_or_cancel(&hub, &mut backoff).await {
                            break;
                        }
                        if stop_if_idle(&hub, &session_id, &frames) {
                            return;
                        }
                        continue;
                    }
                }
            }
        };

        let read = tokio::select! {
            _ = hub.cancel.cancelled() => break,
            r = conn.read_stream(&key, &last_id, block_ms, READ_COUNT, EVENT_FIELD) => r,
        };
        let entries = match read {
            Ok(entries) => entries,
            Err(error) => {
                // ConnectionManager reconnects on its own; just wait before retrying.
                tracing::warn!(session_id, %error, "monitor follower read failed");
                if !sleep_or_cancel(&hub, &mut backoff).await {
                    break;
                }
                if stop_if_idle(&hub, &session_id, &frames) {
                    return;
                }
                continue;
            }
        };
        backoff = MIN_BACKOFF;

        for (id, data) in entries {
            last_id = id.clone();
            let Some(event) = data.and_then(|d| parse_event(&session_id, &id, &d)) else {
                continue;
            };
            let message = rebuild(conn, &session_id, id, event).await;
            match serde_json::to_string(&message) {
                // Fails only when nobody is subscribed; the idle check below handles that.
                Ok(text) => {
                    let _ = frames.send(Utf8Bytes::from(text));
                }
                Err(error) => tracing::warn!(session_id, %error, "failed to encode monitor event"),
            }
        }

        // Checked after every read, not just on timeouts, so a busy stream with no
        // watchers still stops its follower.
        if stop_if_idle(&hub, &session_id, &frames) {
            return;
        }
    }

    hub.release(&session_id, &frames);
    tracing::info!(session_id, "monitor follower stopped: shutdown");
}

/// Releases the session if nobody is subscribed; returns true if the follower should exit.
fn stop_if_idle(hub: &MonitorHub, session_id: &str, frames: &Frames) -> bool {
    let idle = hub.release_if_idle(session_id, frames);
    if idle {
        tracing::info!(session_id, "monitor follower stopped: no subscribers");
    }
    idle
}

fn parse_event(session_id: &str, id: &str, data: &str) -> Option<ApiEvent> {
    match serde_json::from_str(data) {
        Ok(event) => Some(event),
        Err(error) => {
            tracing::warn!(session_id, entry_id = id, %error, "skipping unreadable query event");
            None
        }
    }
}

/// Fetches exactly the artifacts the query returned. Re-running the query instead could
/// include artifacts that landed in the same time range afterwards.
async fn rebuild(
    conn: &mut RedisClient,
    session_id: &str,
    id: String,
    event: ApiEvent,
) -> MonitorMessage {
    let fetched: Result<Vec<Option<Artifact>>, ClientError> =
        conn.get_json_many(&event.artifact_keys).await;
    let (artifacts, missing) = match fetched {
        Ok(values) => split_found(&event.artifact_keys, values),
        Err(error) => {
            tracing::warn!(session_id, entry_id = %id, %error, "failed to fetch mirrored artifacts");
            (Vec::new(), event.artifact_keys.clone())
        }
    };
    MonitorMessage::Event {
        id,
        event: Box::new(event),
        artifacts,
        missing,
    }
}

/// Splits fetched values into the artifacts found and the keys that were missing.
fn split_found(keys: &[String], values: Vec<Option<Artifact>>) -> (Vec<Artifact>, Vec<String>) {
    let mut artifacts = Vec::with_capacity(values.len());
    let mut missing = Vec::new();
    for (key, value) in keys.iter().zip(values) {
        match value {
            Some(artifact) => artifacts.push(artifact),
            None => missing.push(key.clone()),
        }
    }
    (artifacts, missing)
}

/// Waits out the backoff and doubles it; returns false if the server is shutting down.
async fn sleep_or_cancel(hub: &MonitorHub, backoff: &mut Duration) -> bool {
    let wait = *backoff;
    *backoff = (*backoff * 2).min(MAX_BACKOFF);
    tokio::select! {
        _ = hub.cancel.cancelled() => false,
        _ = tokio::time::sleep(wait) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRANSCRIPT_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/transcript_artifact.json"
    ));

    #[test]
    fn split_found_keeps_order_and_reports_missing_keys() {
        let artifact: Artifact = serde_json::from_str(TRANSCRIPT_FIXTURE).unwrap();
        let keys = ["a", "b", "c"].map(String::from);
        let (found, missing) =
            split_found(&keys, vec![Some(artifact.clone()), None, Some(artifact)]);
        assert_eq!(found.len(), 2);
        assert_eq!(missing, vec!["b".to_string()]);
    }

    #[test]
    fn unreadable_events_are_skipped() {
        assert!(parse_event("s1", "1-0", "not json").is_none());
    }
}
