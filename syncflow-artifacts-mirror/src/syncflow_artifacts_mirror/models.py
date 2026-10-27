"""Payload shapes of the query API.

These follow the ts-rs bindings exported by the Rust server
(`web/src/lib/api/bindings/*`, re-exported from `web/src/lib/api/types.ts`).
Update them from there; don't invent fields. `bigint` fields are plain ints.
"""

from typing import Literal, TypedDict

SessionStatus = Literal["queued", "launching", "launched", "running", "stopped", "failed"]

#: Statuses after which a session produces no more queries.
FINISHED_STATUSES: frozenset[str] = frozenset({"stopped", "failed"})


class SessionRecord(TypedDict):
    """A session as stored in Redis (`GET /api/sessions`, `/api/sessions/latest`)."""

    sessionId: str
    status: SessionStatus
    livekitServerUrl: str
    participantId: str
    participantName: str | None
    launchMode: str
    startedAt: int
    endedAt: int | None


class WordInfo(TypedDict):
    """One word of a transcript."""

    word: str
    start_time: float
    end_time: float
    confidence: float


class Artifact(TypedDict):
    """A transcript artifact (the only artifact kind today)."""

    session_id: str | None
    topic: str
    kind: Literal["transcript"]
    provider: str
    timestamp_utc: str
    participant_id: str
    participant_identity: str | None
    track_id: str
    room_name: str
    audio_start_time: float
    audio_end_time: float
    track_timestamp_start: float | None
    track_timestamp_end: float | None
    track_timestamp_start_utc: str | None
    track_timestamp_end_utc: str | None
    transcript: str
    confidence: float
    is_final: bool
    language_code: str
    detected_language: str | None
    speaker_label: str | None
    channel: str | None
    words: list[WordInfo]


class ArtifactRequest(TypedDict):
    """The query a client sent (`POST /api/artifacts` body)."""

    kind: str
    session_id: str
    participant_id: str
    start_ts: int | None
    end_ts: int | None


class RequestOrigin(TypedDict):
    """Who sent a query and how."""

    transport: Literal["http", "ws"]
    client_ip: str
    connection_id: str | None
    packet_id: str | None
    delay_ms: int | None


class ApiEvent(TypedDict):
    """Metadata recorded for one served query."""

    replica_id: str
    origin: RequestOrigin
    request: ArtifactRequest
    served_at: str
    latency_ms: int
    status: int
    error: str | None
    artifact_keys: list[str]


class MonitorEvent(TypedDict):
    """A `type: "event"` frame from `/api/monitor/ws`: one query and the artifacts it returned."""

    type: Literal["event"]
    id: str
    event: ApiEvent
    artifacts: list[Artifact]
    missing: list[str]


class LaggedMessage(TypedDict):
    """A `type: "lagged"` frame: the server skipped `missed` events for this client."""

    type: Literal["lagged"]
    missed: int


class TaskResult(TypedDict):
    """One LLM result written by the LLM handler."""

    session_id: str
    event_id: str
    participant_id: str
    start_ts: int | None
    end_ts: int | None
    task: str
    #: `X-request-id` sent to the edge server: the query's `packet_id`, else a fresh UUID.
    request_id: str
    discourse: str
    response: str | None
    #: Edge server URL the request went to (None if skipped before sending).
    server: str | None
    latency_s: float | None
    error: str | None
    #: Full edge LLM response body (`id`, `usage`, edgeserve `metrics`, `request_id`; `record`
    #: with `--return-record`), or the server's error body when the call was rejected.
    llm_response: dict | None
