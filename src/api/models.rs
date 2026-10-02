use serde::Serialize;
use syncflow_shared::project_models::{ProjectSessionResponse, SessionParticipantResponse};
use ts_rs::TS;

const NANOS_PER_MILLI: i64 = 1_000_000;
const MILLIS_PER_SEC: i64 = 1_000;

/// A SyncFlow session as served to the web UI; all timestamps are Unix milliseconds.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct SessionDetails {
    pub id: String,
    pub name: String,
    pub status: String,
    pub comments: String,
    #[ts(type = "number")]
    pub started_at: i64,
    #[ts(type = "number")]
    pub duration_secs: i64,
    pub max_participants: i32,
    #[ts(type = "number")]
    pub num_participants: i64,
    #[ts(type = "number")]
    pub num_recordings: i64,
    pub participants: Vec<SessionParticipant>,
}

/// A participant of a SyncFlow session; timestamps are Unix milliseconds.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct SessionParticipant {
    pub id: String,
    pub identity: String,
    pub name: String,
    #[ts(type = "number")]
    pub joined_at: i64,
    #[ts(type = "number | null")]
    pub left_at: Option<i64>,
}

impl From<ProjectSessionResponse> for SessionDetails {
    fn from(value: ProjectSessionResponse) -> Self {
        Self {
            id: value.id,
            name: value.name,
            status: value.status,
            comments: value.comments,
            // SyncFlow reports session start in seconds.
            started_at: i64::try_from(value.started_at)
                .unwrap_or_default()
                .saturating_mul(MILLIS_PER_SEC),
            duration_secs: value.duration,
            max_participants: value.max_participants,
            num_participants: value.num_participants,
            num_recordings: value.num_recordings,
            participants: value.participants.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<SessionParticipantResponse> for SessionParticipant {
    fn from(value: SessionParticipantResponse) -> Self {
        Self {
            id: value.id,
            identity: value.identity,
            name: value.name,
            // SyncFlow reports participant join/leave in nanoseconds.
            joined_at: value.joined_at / NANOS_PER_MILLI,
            left_at: value.left_at.map(|t| t / NANOS_PER_MILLI),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_timestamps_to_millis() {
        let response: ProjectSessionResponse = serde_json::from_value(serde_json::json!({
            "id": "s1",
            "name": "demo",
            "startedAt": 1_700_000_000,
            "comments": "",
            "emptyTimeout": 600,
            "maxParticipants": 10,
            "livekitRoomName": "room",
            "projectId": "p1",
            "status": "Started",
            "numParticipants": 1,
            "numRecordings": 0,
            "participants": [{
                "id": "u1",
                "identity": "alice",
                "name": "Alice",
                "joinedAt": 1_700_000_005_000_000_000_i64,
                "leftAt": null,
                "sessionId": "s1",
                "tracks": []
            }],
            "duration": 42
        }))
        .unwrap();

        let details = SessionDetails::from(response);
        assert_eq!(details.started_at, 1_700_000_000_000);
        assert_eq!(details.duration_secs, 42);
        assert_eq!(details.participants[0].joined_at, 1_700_000_005_000);
        assert_eq!(details.participants[0].left_at, None);
    }
}
