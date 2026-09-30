

pub struct ArtifactRequest {
    pub kind: String,
    pub session_id: String,
    pub participant_id: String,
    pub start_ts: Option<i64>,
    pub end_ts: Option<i64>,
}