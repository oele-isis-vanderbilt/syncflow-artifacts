//! Query traffic mirroring across replicas.
//!
//! Every artifact query, from any replica, is appended (metadata only) to its session's
//! Redis stream `{session:<sid>}:api_events` before the response goes out. On each
//! replica, `MonitorHub` runs one follower per watched session: it reads the stream,
//! rebuilds each response from the exact artifact keys the event lists, and broadcasts
//! it to that replica's `GET /api/monitor/ws` clients. Clients only get what is
//! broadcast after they connect; there is no replay.

mod event;
mod follower;
mod hub;

use std::{net::IpAddr, net::SocketAddr, sync::Arc};

use axum::http::HeaderMap;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub use event::{ApiEvent, MonitorMessage, RequestOrigin, Transport};
pub use hub::MonitorHub;

use crate::{
    common::{MonitorConfig, RedisConfig},
    redis::{RedisClient, keys},
};

/// Stream entry field that holds the JSON-encoded `ApiEvent`.
const EVENT_FIELD: &str = "data";

/// Records query events and hands out mirror subscriptions; cheap to clone.
#[derive(Clone)]
pub struct MonitorHandle {
    redis: RedisClient,
    config: Arc<MonitorConfig>,
    replica_id: Arc<str>,
    hub: Arc<MonitorHub>,
}

impl MonitorHandle {
    /// Builds the handle; followers stop when `cancel` fires.
    pub fn new(
        redis: RedisClient,
        redis_config: &RedisConfig,
        config: MonitorConfig,
        cancel: CancellationToken,
    ) -> Self {
        let replica_id = config
            .replica_id
            .clone()
            .or_else(|| std::env::var("HOSTNAME").ok().filter(|h| !h.is_empty()))
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        let config = Arc::new(config);
        let hub = Arc::new(MonitorHub::new(
            redis.clone(),
            redis_config.clone(),
            config.clone(),
            cancel,
        ));
        Self {
            redis,
            config,
            replica_id: replica_id.into(),
            hub,
        }
    }

    /// Mirroring settings.
    pub fn config(&self) -> &MonitorConfig {
        &self.config
    }

    /// Name of this replica in recorded events.
    pub fn replica_id(&self) -> &str {
        &self.replica_id
    }

    /// The per-session followers on this replica.
    pub fn hub(&self) -> &Arc<MonitorHub> {
        &self.hub
    }

    /// Appends `event` to its session's stream. A failed write is logged and never fails
    /// the query: the client already has its answer, only the mirror misses it.
    pub async fn record(&self, event: &ApiEvent) {
        if !self.config.enabled {
            return;
        }
        let session_id = event.request.session_id.as_str();
        // An invalid session id already failed the query; there is no stream to write to.
        let Ok(key) = keys::api_events_key(session_id) else {
            return;
        };
        let data = match serde_json::to_string(event) {
            Ok(data) => data,
            Err(error) => {
                tracing::warn!(session_id, %error, "failed to encode query event");
                return;
            }
        };
        let mut redis = self.redis.clone();
        if let Err(error) = redis
            .xadd_capped(
                &key,
                self.config.stream_maxlen,
                self.config.stream_ttl_seconds,
                EVENT_FIELD,
                &data,
            )
            .await
        {
            tracing::warn!(session_id, %error, "failed to record query event");
        }
    }
}

/// Client IP of a request: the left-most `X-Forwarded-For` entry when trusted and valid,
/// else the socket peer, else unspecified (e.g. in-process tests without a socket).
pub fn client_ip(
    peer: Option<SocketAddr>,
    headers: &HeaderMap,
    trust_forwarded_for: bool,
) -> IpAddr {
    let forwarded = trust_forwarded_for
        .then(|| headers.get("x-forwarded-for")?.to_str().ok())
        .flatten()
        .and_then(|value| value.split(',').next())
        .and_then(|first| first.trim().parse::<IpAddr>().ok());
    forwarded
        .or(peer.map(|p| p.ip()))
        .unwrap_or(IpAddr::from([0, 0, 0, 0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(xff: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_str(xff).unwrap());
        headers
    }

    #[test]
    fn uses_peer_when_forwarded_for_is_not_trusted() {
        let peer = "10.0.0.2:5000".parse().ok();
        let ip = client_ip(peer, &headers("203.0.113.9"), false);
        assert_eq!(ip, "10.0.0.2".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn uses_left_most_forwarded_for_when_trusted() {
        let peer = "10.0.0.2:5000".parse().ok();
        let ip = client_ip(peer, &headers(" 203.0.113.9 , 10.0.0.1"), true);
        assert_eq!(ip, "203.0.113.9".parse::<IpAddr>().unwrap());
        let ip = client_ip(peer, &headers("2001:db8::1"), true);
        assert_eq!(ip, "2001:db8::1".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn falls_back_to_peer_on_missing_or_malformed_forwarded_for() {
        let peer = "10.0.0.2:5000".parse().ok();
        let expected = "10.0.0.2".parse::<IpAddr>().unwrap();
        assert_eq!(client_ip(peer, &headers("not-an-ip"), true), expected);
        assert_eq!(client_ip(peer, &HeaderMap::new(), true), expected);
        assert_eq!(
            client_ip(None, &HeaderMap::new(), true),
            "0.0.0.0".parse::<IpAddr>().unwrap()
        );
    }
}
