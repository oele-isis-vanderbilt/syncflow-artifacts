//! One broadcast channel and follower per watched session, per replica.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};

use axum::extract::ws::Utf8Bytes;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

use super::follower;
use crate::{
    common::{MonitorConfig, RedisConfig},
    redis::{ClientError, RedisClient, keys},
};

/// Pre-serialized `MonitorMessage` frames, shared by every client of a session.
pub type Frames = broadcast::Sender<Utf8Bytes>;

/// Tracks the sessions this replica is mirroring.
pub struct MonitorHub {
    /// Shared multiplexed client, for the non-blocking start-ID lookup.
    redis: RedisClient,
    /// Followers open their own connection from this, since `XREAD BLOCK` holds it.
    pub(super) redis_config: RedisConfig,
    pub(super) config: Arc<MonitorConfig>,
    pub(super) cancel: CancellationToken,
    sessions: Mutex<HashMap<String, Frames>>,
}

impl MonitorHub {
    pub(super) fn new(
        redis: RedisClient,
        redis_config: RedisConfig,
        config: Arc<MonitorConfig>,
        cancel: CancellationToken,
    ) -> Self {
        Self {
            redis,
            redis_config,
            config,
            cancel,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    /// Subscribes to a session's mirror, starting its follower if none is running here.
    /// The receiver gets every query recorded from about now on.
    pub async fn subscribe(
        self: &Arc<Self>,
        session_id: &str,
    ) -> Result<broadcast::Receiver<Utf8Bytes>, ClientError> {
        let key = keys::api_events_key(session_id)?;
        if let Some(frames) = self.lock().get(session_id) {
            return Ok(frames.subscribe());
        }

        // Start after the current newest entry rather than at `$`, so queries recorded
        // between this lookup and the follower's first read are still delivered.
        let start_id = self
            .redis
            .clone()
            .last_stream_id(&key)
            .await?
            .unwrap_or_else(|| "0-0".to_string());

        let mut sessions = self.lock();
        // Another client may have started a follower while we looked up the start ID.
        if let Some(frames) = sessions.get(session_id) {
            return Ok(frames.subscribe());
        }
        let (frames, receiver) = broadcast::channel(self.config.broadcast_capacity.get());
        sessions.insert(session_id.to_string(), frames.clone());
        drop(sessions);

        tracing::info!(session_id, start_id, "starting monitor follower");
        tokio::spawn(follower::run(
            self.clone(),
            session_id.to_string(),
            key,
            start_id,
            frames,
        ));
        Ok(receiver)
    }

    /// Token that fires when the server shuts down; mirror connections stop on it.
    pub fn shutdown_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    /// Whether this replica has a follower for `session_id`.
    pub fn is_following(&self, session_id: &str) -> bool {
        self.lock().contains_key(session_id)
    }

    /// Removes the session's entry if nobody is subscribed; returns whether it did.
    ///
    /// The check and the removal happen under one lock, and `subscribe` takes the same
    /// lock, so a new client never gets a channel whose follower is about to exit.
    pub(super) fn release_if_idle(&self, session_id: &str, frames: &Frames) -> bool {
        let mut sessions = self.lock();
        if frames.receiver_count() > 0 {
            return false;
        }
        if sessions
            .get(session_id)
            .is_some_and(|current| current.same_channel(frames))
        {
            sessions.remove(session_id);
        }
        true
    }

    /// Removes the session's entry unconditionally (follower shutting down).
    pub(super) fn release(&self, session_id: &str, frames: &Frames) {
        let mut sessions = self.lock();
        if sessions
            .get(session_id)
            .is_some_and(|current| current.same_channel(frames))
        {
            sessions.remove(session_id);
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Frames>> {
        // The map stays consistent even if a holder panicked: every update is one call.
        self.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }
}
