//! Event recorded for every artifact query, and the mirror's wire format.

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{api::artifacts::ArtifactRequest, common::Artifact};

/// Which API served a query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum Transport {
    Http,
    Ws,
}

/// Where a query came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct RequestOrigin {
    pub transport: Transport,
    #[ts(type = "string")]
    pub client_ip: IpAddr,
    /// Set for WebSocket queries: one id per connection.
    #[ts(type = "string | null")]
    pub connection_id: Option<Uuid>,
    /// Set for WebSocket queries: the client's `packet_id`.
    #[ts(type = "string | null")]
    pub packet_id: Option<Uuid>,
    /// Set for WebSocket queries: the delay applied before querying (ms).
    #[ts(type = "number | null")]
    pub delay_ms: Option<u64>,
}

impl RequestOrigin {
    /// Origin of a `POST /api/artifacts` request.
    pub fn http(client_ip: IpAddr) -> Self {
        Self {
            transport: Transport::Http,
            client_ip,
            connection_id: None,
            packet_id: None,
            delay_ms: None,
        }
    }
}

/// One served query, stored in its session's event stream. Metadata only: the
/// artifacts themselves are referenced by key.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct ApiEvent {
    pub replica_id: String,
    pub origin: RequestOrigin,
    pub request: ArtifactRequest,
    pub served_at: DateTime<Utc>,
    #[ts(type = "number")]
    pub latency_ms: u64,
    /// HTTP status the query was answered with.
    pub status: u16,
    /// Client-safe error message when the query failed.
    pub error: Option<String>,
    /// Keys of the artifacts the query returned, in order.
    pub artifact_keys: Vec<String>,
}

/// A frame sent on `GET /api/monitor/ws`.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum MonitorMessage {
    /// A served query and the artifacts it returned. `id` is the stream entry ID:
    /// unique, and increasing within a session.
    Event {
        id: String,
        event: Box<ApiEvent>,
        artifacts: Vec<Artifact>,
        /// Keys from `event.artifact_keys` that expired before the mirror read them.
        missing: Vec<String>,
    },
    /// This client fell behind and `missed` messages were skipped; the stream continues.
    Lagged {
        #[ts(type = "number")]
        missed: u64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event() -> ApiEvent {
        ApiEvent {
            replica_id: "api-1".to_string(),
            origin: RequestOrigin::http("10.0.0.7".parse().unwrap()),
            request: ArtifactRequest {
                kind: "transcript".to_string(),
                session_id: "s1".to_string(),
                participant_id: "p1".to_string(),
                start_ts: Some(5),
                end_ts: None,
            },
            served_at: DateTime::from_timestamp_millis(1_000).unwrap(),
            latency_ms: 3,
            status: 200,
            error: None,
            artifact_keys: vec!["{session:s1}:artifact:transcript:p1:a".to_string()],
        }
    }

    #[test]
    fn event_round_trips_through_json() {
        let text = serde_json::to_string(&event()).unwrap();
        let back: ApiEvent = serde_json::from_str(&text).unwrap();
        assert_eq!(back.origin, event().origin);
        assert_eq!(back.artifact_keys, event().artifact_keys);
        assert_eq!(back.request.start_ts, Some(5));
    }

    #[test]
    fn messages_are_tagged_by_type() {
        let lagged = serde_json::to_value(MonitorMessage::Lagged { missed: 4 }).unwrap();
        assert_eq!(lagged, json!({ "type": "lagged", "missed": 4 }));

        let message = MonitorMessage::Event {
            id: "1-0".to_string(),
            event: Box::new(event()),
            artifacts: Vec::new(),
            missing: Vec::new(),
        };
        let value = serde_json::to_value(message).unwrap();
        assert_eq!(value["type"], "event");
        assert_eq!(value["id"], "1-0");
        assert_eq!(value["event"]["origin"]["transport"], "http");
        assert_eq!(value["event"]["origin"]["client_ip"], "10.0.0.7");
    }
}
