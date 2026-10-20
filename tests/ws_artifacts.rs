//! End-to-end test of `/api/artifacts/ws`. Needs the test Redis from
//! `tests/fixtures/config.test.toml` (localhost:6378).

use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use syncflow_artifacts::api::{AppState, router};
use syncflow_artifacts::common::{
    AppConfig, Artifact, ArtifactsCrud, SessionCrud, SessionRecord, SessionStatus,
};
use syncflow_artifacts::redis::RedisClient;
use syncflow_client::ProjectClient;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

const CONFIG_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/config.test.toml"
);
const TRANSCRIPT_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/transcript_artifact.json"
));
const TRANSCRIPT_WITH_IDENTITY_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/transcript_artifact_with_identity.json"
));

/// Starts the API on an ephemeral port with one stored transcript; returns the ws URL and session id.
async fn start_server() -> (String, String) {
    start_server_with(TRANSCRIPT_FIXTURE).await
}

/// Like `start_server`, but stores the given artifact fixture.
async fn start_server_with(fixture: &str) -> (String, String) {
    let config = AppConfig::build(Some(CONFIG_FIXTURE.to_string())).unwrap();
    let redis = RedisClient::new_from_config(&config.redis).await.unwrap();
    let artifacts_crud = ArtifactsCrud::new(redis.clone());

    let session_id = Uuid::new_v4().to_string();
    let mut artifact: Artifact = serde_json::from_str(fixture).unwrap();
    artifact.set_session_id(session_id.clone());
    artifacts_crud.store_artifact(&artifact).await.unwrap();

    let state = AppState {
        session_crud: SessionCrud::new(redis),
        artifacts_crud,
        syncflow_client: ProjectClient::from(&config.syncflow),
        ws_config: config.websocket.clone(),
        api_config: config.api.clone(),
    };
    (serve(state).await, session_id)
}

/// Serves the API on an ephemeral port; returns the ws URL.
async fn serve(state: AppState) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router(state)).await });
    format!("ws://{addr}/api/artifacts/ws")
}

fn request(session_id: &str, delay_ms: u64) -> (String, Value) {
    let packet_id = Uuid::new_v4().to_string();
    let body = json!({
        "packet_id": packet_id,
        "delay_ms": delay_ms,
        "kind": "transcript",
        "session_id": session_id,
        "participant_id": "umesh",
        "start_ts": null,
        "end_ts": null,
    });
    (packet_id, body)
}

async fn next_json<S>(socket: &mut S) -> Value
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
        .await
        .expect("timed out waiting for a reply")
        .expect("socket closed")
        .unwrap();
    serde_json::from_str(frame.to_text().unwrap()).unwrap()
}

#[tokio::test]
async fn replies_are_tagged_and_delayed() {
    let (url, session_id) = start_server().await;
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();

    let (slow_id, slow) = request(&session_id, 600);
    let (fast_id, fast) = request(&session_id, 100);
    let started = Instant::now();
    socket.send(Message::text(slow.to_string())).await.unwrap();
    socket.send(Message::text(fast.to_string())).await.unwrap();

    let first = next_json(&mut socket).await;
    let first_elapsed = started.elapsed();
    let second = next_json(&mut socket).await;
    let second_elapsed = started.elapsed();

    // The shorter delay is answered first even though it was sent second.
    assert_eq!(first["type"], "artifacts");
    assert_eq!(first["packet_id"], fast_id.as_str());
    assert_eq!(second["packet_id"], slow_id.as_str());
    assert!(
        first_elapsed >= Duration::from_millis(100),
        "{first_elapsed:?}"
    );
    assert!(
        second_elapsed >= Duration::from_millis(600),
        "{second_elapsed:?}"
    );

    for reply in [&first, &second] {
        let artifacts = reply["artifacts"].as_array().unwrap();
        assert_eq!(artifacts.len(), 1);
        assert_eq!(artifacts[0]["session_id"], session_id.as_str());
    }
}

#[tokio::test]
async fn malformed_frames_get_errors_and_connection_stays_open() {
    let (url, session_id) = start_server().await;
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();

    socket.send(Message::text("not json")).await.unwrap();
    let error = next_json(&mut socket).await;
    assert_eq!(error["type"], "error");
    assert_eq!(error["status"], 400);
    assert_eq!(error["packet_id"], Value::Null);

    let packet_id = Uuid::new_v4().to_string();
    let missing = json!({ "packet_id": packet_id, "kind": "transcript" });
    socket
        .send(Message::text(missing.to_string()))
        .await
        .unwrap();
    let error = next_json(&mut socket).await;
    assert_eq!(error["status"], 400);
    assert_eq!(error["packet_id"], packet_id.as_str());

    let (ok_id, ok) = request(&session_id, 0);
    socket.send(Message::text(ok.to_string())).await.unwrap();
    let reply = next_json(&mut socket).await;
    assert_eq!(reply["type"], "artifacts");
    assert_eq!(reply["packet_id"], ok_id.as_str());
}

#[tokio::test]
async fn participant_identity_is_returned_and_lookup_stays_on_id() {
    let (url, session_id) = start_server_with(TRANSCRIPT_WITH_IDENTITY_FIXTURE).await;
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();

    // `request` queries by participant_id "umesh", not by the LiveKit identity.
    let (packet_id, body) = request(&session_id, 0);
    socket.send(Message::text(body.to_string())).await.unwrap();
    let reply = next_json(&mut socket).await;

    assert_eq!(reply["packet_id"], packet_id.as_str());
    let artifacts = reply["artifacts"].as_array().unwrap();
    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0]["participant_id"], "umesh");
    assert_eq!(artifacts[0]["participant_identity"], "PA_umesh_livekit");
}

/// A transcript for `participant_id` in `session_id`, scored at `track_start_ms`.
fn transcript(session_id: &str, participant_id: &str, track_start_ms: i64) -> Artifact {
    let mut value: Value = serde_json::from_str(TRANSCRIPT_FIXTURE).unwrap();
    value["participant_id"] = participant_id.into();
    value["track_timestamp_start_utc"] = chrono::DateTime::from_timestamp_millis(track_start_ms)
        .unwrap()
        .to_rfc3339()
        .into();
    let mut artifact: Artifact = serde_json::from_value(value).unwrap();
    artifact.set_session_id(session_id.to_string());
    artifact
}

fn session_record(session_id: &str) -> SessionRecord {
    SessionRecord {
        session_id: session_id.to_string(),
        status: SessionStatus::Running,
        livekit_server_url: "wss://livekit.test".to_string(),
        participant_id: "listener".to_string(),
        participant_name: None,
        launch_mode: "dispatcher".to_string(),
        started_at: chrono::Utc::now().timestamp_millis(),
        ended_at: None,
    }
}

#[tokio::test]
async fn query_without_session_id_merges_active_sessions() {
    let config = AppConfig::build(Some(CONFIG_FIXTURE.to_string())).unwrap();
    let redis = RedisClient::new_from_config(&config.redis).await.unwrap();
    let artifacts_crud = ArtifactsCrud::new(redis.clone());
    let session_crud = SessionCrud::new(redis);

    // A unique participant keeps other tests' active sessions out of the result.
    let participant = Uuid::new_v4().to_string();
    let [s1, s2, stopped] = std::array::from_fn(|_| Uuid::new_v4().to_string());
    for sid in [&s1, &s2, &stopped] {
        session_crud
            .session_started(&session_record(sid))
            .await
            .unwrap();
    }
    session_crud.session_stopped(&stopped, false).await.unwrap();
    for (sid, ts) in [(&s2, 2_000), (&s1, 1_000), (&stopped, 1_500), (&s1, 3_000)] {
        artifacts_crud
            .store_artifact(&transcript(sid, &participant, ts))
            .await
            .unwrap();
    }

    let url = serve(AppState {
        session_crud,
        artifacts_crud,
        syncflow_client: ProjectClient::from(&config.syncflow),
        ws_config: config.websocket.clone(),
        api_config: config.api.clone(),
    })
    .await;
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();

    let sessions_of = |reply: &Value| -> Vec<String> {
        reply["artifacts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["session_id"].as_str().unwrap().to_string())
            .collect()
    };
    for session_field in [None, Some("")] {
        let mut body = json!({
            "packet_id": Uuid::new_v4().to_string(),
            "delay_ms": 0,
            "kind": "transcript",
            "participant_id": participant,
        });
        if let Some(sid) = session_field {
            body["session_id"] = sid.into();
        }
        socket.send(Message::text(body.to_string())).await.unwrap();
        let reply = next_json(&mut socket).await;
        assert_eq!(reply["type"], "artifacts", "{reply}");
        // Time-ordered across sessions; the stopped session is left out.
        assert_eq!(
            sessions_of(&reply),
            vec![s1.clone(), s2.clone(), s1.clone()]
        );
    }

    // An explicit session id still reads only that session, active or not.
    let mut body = json!({
        "packet_id": Uuid::new_v4().to_string(),
        "delay_ms": 0,
        "kind": "transcript",
        "participant_id": participant,
        "session_id": stopped,
    });
    socket.send(Message::text(body.to_string())).await.unwrap();
    let reply = next_json(&mut socket).await;
    assert_eq!(sessions_of(&reply), vec![stopped.clone()]);
    body["session_id"] = s2.clone().into();
    socket.send(Message::text(body.to_string())).await.unwrap();
    assert_eq!(sessions_of(&next_json(&mut socket).await), vec![s2.clone()]);
}
