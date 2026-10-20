//! Wire format for the WebSocket artifact query endpoint.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{api::artifacts::ArtifactRequest, common::Artifact, error::AppError};

/// A client request: an `ArtifactRequest` tagged with a packet id and an optional delay.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct WsArtifactRequest {
    #[ts(type = "string")]
    pub packet_id: Uuid,
    /// Overrides the server's default delay (ms); clamped to the configured maximum.
    #[serde(default)]
    #[ts(optional, as = "Option<f64>")]
    pub delay_ms: Option<u64>,
    #[serde(flatten)]
    pub request: ArtifactRequest,
}

/// A text frame that is not a valid `WsArtifactRequest`.
#[derive(Debug)]
pub struct InvalidFrame {
    /// Packet id, when it could still be read from the frame.
    pub packet_id: Option<Uuid>,
    pub error: AppError,
}

impl WsArtifactRequest {
    /// Parses a text frame, keeping the packet id (when readable) on failure.
    pub fn parse(text: &str) -> Result<Self, Box<InvalidFrame>> {
        serde_json::from_str(text).map_err(|e| {
            Box::new(InvalidFrame {
                packet_id: packet_id_hint(text),
                error: AppError::InvalidWsMessage(e),
            })
        })
    }
}

/// Best-effort packet id from a frame that failed to parse, so the client can correlate the error.
fn packet_id_hint(text: &str) -> Option<Uuid> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    Uuid::parse_str(value.get("packet_id")?.as_str()?).ok()
}

/// A server reply, correlated to its request by `packet_id`.
#[derive(Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum WsServerMessage {
    /// The same artifacts `POST /api/artifacts` returns for this request.
    Artifacts {
        #[ts(type = "string")]
        packet_id: Uuid,
        artifacts: Vec<Artifact>,
    },
    /// The request failed; `packet_id` is null when the frame could not be read at all.
    Error {
        #[ts(type = "string | null")]
        packet_id: Option<Uuid>,
        status: u16,
        error: String,
    },
}

impl WsServerMessage {
    /// Builds an error frame with the same status and client-safe message as the HTTP API.
    pub fn from_error(packet_id: Option<Uuid>, err: &AppError) -> Self {
        WsServerMessage::Error {
            packet_id,
            status: err.status().as_u16(),
            error: err.public_message(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "6f1c2b9e-1d2a-4c3b-9a8f-0e1d2c3b4a59";

    #[test]
    fn parses_request_with_flattened_fields_and_delay() {
        let text = format!(
            r#"{{"packet_id":"{ID}","delay_ms":500,"kind":"transcript","session_id":"s1","participant_id":"p1","start_ts":1000,"end_ts":null}}"#
        );
        let req = WsArtifactRequest::parse(&text).unwrap();
        assert_eq!(req.packet_id.to_string(), ID);
        assert_eq!(req.delay_ms, Some(500));
        assert_eq!(req.request.kind, "transcript");
        assert_eq!(req.request.session_id(), Some("s1"));
        assert_eq!(req.request.participant_id, "p1");
        assert_eq!(req.request.start_ts, Some(1000));
        assert_eq!(req.request.end_ts, None);
    }

    #[test]
    fn delay_is_optional() {
        let text = format!(
            r#"{{"packet_id":"{ID}","kind":"transcript","session_id":"s1","participant_id":"p1"}}"#
        );
        let req = WsArtifactRequest::parse(&text).unwrap();
        assert_eq!(req.delay_ms, None);
        assert_eq!(req.request.start_ts, None);
    }

    #[test]
    fn session_id_is_optional() {
        let text = format!(r#"{{"packet_id":"{ID}","kind":"transcript","participant_id":"p1"}}"#);
        let req = WsArtifactRequest::parse(&text).unwrap();
        assert_eq!(req.request.session_id(), None);
    }

    #[test]
    fn invalid_frame_keeps_packet_id_when_readable() {
        let text = format!(r#"{{"packet_id":"{ID}","kind":"transcript"}}"#);
        let invalid = WsArtifactRequest::parse(&text).unwrap_err();
        assert_eq!(
            invalid.packet_id.map(|p| p.to_string()).as_deref(),
            Some(ID)
        );
        assert_eq!(invalid.error.status().as_u16(), 400);

        let invalid = WsArtifactRequest::parse("not json").unwrap_err();
        assert_eq!(invalid.packet_id, None);

        let invalid = WsArtifactRequest::parse(
            r#"{"packet_id":"nope","kind":"transcript","session_id":"s","participant_id":"p"}"#,
        )
        .unwrap_err();
        assert_eq!(invalid.packet_id, None);
    }

    #[test]
    fn serializes_tagged_replies() {
        let id = Uuid::parse_str(ID).unwrap();
        let ok = serde_json::to_value(WsServerMessage::Artifacts {
            packet_id: id,
            artifacts: vec![],
        })
        .unwrap();
        assert_eq!(
            ok,
            serde_json::json!({ "type": "artifacts", "packet_id": ID, "artifacts": [] })
        );

        let err = serde_json::to_value(WsServerMessage::from_error(None, &AppError::WsQueueFull))
            .unwrap();
        assert_eq!(err["type"], "error");
        assert_eq!(err["packet_id"], serde_json::Value::Null);
        assert_eq!(err["status"], 429);
    }
}
