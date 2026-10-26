//! End-to-end tests of query mirroring (`GET /api/monitor/ws`) across two replicas that
//! share one Redis. Needs the test Redis from `tests/fixtures/config.test.toml`
//! (localhost:6378).

use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use futures_util::{SinkExt, StreamExt};
use redis::AsyncCommands;
use redis::streams::StreamRangeReply;
use serde_json::{Value, json};
use syncflow_artifacts::api::{AppState, router};
use syncflow_artifacts::common::{AppConfig, Artifact, ArtifactsCrud, SessionCrud};
use syncflow_artifacts::monitor::MonitorHandle;
use syncflow_artifacts::redis::{RedisClient, keys};
use syncflow_client::ProjectClient;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;
use uuid::Uuid;

const CONFIG_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/config.test.toml"
);
const TRANSCRIPT_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/transcript_artifact.json"
));

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// One API replica on an ephemeral port.
struct Replica {
    addr: SocketAddr,
    state: AppState,
}

impl Replica {
    async fn start(replica_id: &str) -> Self {
        Self::start_configured(replica_id, |_| {}).await
    }

    /// Like `start`, with the loaded config adjusted first.
    async fn start_configured(replica_id: &str, adjust: impl FnOnce(&mut AppConfig)) -> Self {
        let mut config = AppConfig::build(Some(CONFIG_FIXTURE.to_string())).unwrap();
        adjust(&mut config);
        let redis = RedisClient::new_from_config(&config.redis).await.unwrap();
        let mut monitor_config = config.monitor.clone();
        monitor_config.replica_id = Some(replica_id.to_string());
        // Short blocks so idle followers stop quickly in tests.
        monitor_config.block_ms = 200;
        monitor_config.trust_forwarded_for = true;
        let state = AppState {
            session_crud: SessionCrud::new(redis.clone()),
            artifacts_crud: ArtifactsCrud::new(redis.clone()),
            syncflow_client: ProjectClient::from(&config.syncflow),
            ws_config: config.websocket.clone(),
            monitor: MonitorHandle::new(
                redis,
                &config.redis,
                monitor_config,
                CancellationToken::new(),
            ),
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, app).await });
        Self { addr, state }
    }

    async fn mirror(&self, session_id: &str) -> Socket {
        let url = format!("ws://{}/api/monitor/ws?session_id={session_id}", self.addr);
        tokio_tungstenite::connect_async(url).await.unwrap().0
    }

    /// `POST /api/artifacts` from a client behind a proxy that reports `client_ip`.
    async fn http_query(&self, session_id: &str, start_ts: i64, client_ip: &str) -> Vec<Value> {
        let mut request = Request::post("/api/artifacts")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", client_ip)
            .body(Body::from(query_body(session_id, start_ts).to_string()))
            .unwrap();
        let peer: SocketAddr = "10.0.0.1:4000".parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = router(self.state.clone()).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    /// One query over `/api/artifacts/ws`; returns its packet id.
    async fn ws_query(&self, session_id: &str, start_ts: i64) -> String {
        let url = format!("ws://{}/api/artifacts/ws", self.addr);
        let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();
        let packet_id = Uuid::new_v4().to_string();
        let mut body = query_body(session_id, start_ts);
        body["packet_id"] = json!(packet_id);
        body["delay_ms"] = json!(0);
        socket.send(Message::text(body.to_string())).await.unwrap();
        let reply = next_json(&mut socket).await;
        assert_eq!(reply["packet_id"], packet_id.as_str());
        packet_id
    }
}

fn query_body(session_id: &str, start_ts: i64) -> Value {
    json!({
        "kind": "transcript",
        "session_id": session_id,
        "participant_id": "umesh",
        "start_ts": start_ts,
        "end_ts": null,
    })
}

/// Stores the transcript fixture under `session_id`.
async fn store_transcript(state: &AppState, session_id: &str) {
    let mut artifact: Artifact = serde_json::from_str(TRANSCRIPT_FIXTURE).unwrap();
    artifact.set_session_id(session_id.to_string());
    state
        .artifacts_crud
        .store_artifact(&artifact)
        .await
        .unwrap();
}

async fn next_json(socket: &mut Socket) -> Value {
    let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
        .await
        .expect("timed out waiting for a frame")
        .expect("socket closed")
        .unwrap();
    serde_json::from_str(frame.to_text().unwrap()).unwrap()
}

/// Asserts nothing arrives on the mirror for a short while.
async fn assert_quiet(socket: &mut Socket) {
    let next = tokio::time::timeout(Duration::from_millis(500), socket.next()).await;
    assert!(next.is_err(), "unexpected frame: {next:?}");
}

#[tokio::test]
async fn mirrors_http_and_ws_queries_from_every_replica() {
    let (a, b) = (
        Replica::start("replica-a").await,
        Replica::start("replica-b").await,
    );
    let session_id = Uuid::new_v4().to_string();
    store_transcript(&a.state, &session_id).await;
    let mut mirror = b.mirror(&session_id).await;

    // An HTTP query on A reaches the mirror on B.
    a.http_query(&session_id, 0, "203.0.113.9").await;
    let message = next_json(&mut mirror).await;
    assert_eq!(message["type"], "event");
    let event = &message["event"];
    assert_eq!(event["replica_id"], "replica-a");
    assert_eq!(event["origin"]["transport"], "http");
    assert_eq!(event["origin"]["client_ip"], "203.0.113.9");
    assert_eq!(event["status"], 200);
    assert_eq!(event["request"]["session_id"], session_id.as_str());
    assert_eq!(event["artifact_keys"].as_array().unwrap().len(), 1);
    assert_eq!(message["artifacts"].as_array().unwrap().len(), 1);
    assert_eq!(message["artifacts"][0]["participant_id"], "umesh");
    assert_eq!(message["missing"], json!([]));

    // A WebSocket query on B, tagged with its packet id.
    let packet_id = b.ws_query(&session_id, 0).await;
    let message = next_json(&mut mirror).await;
    let event = &message["event"];
    assert_eq!(event["replica_id"], "replica-b");
    assert_eq!(event["origin"]["transport"], "ws");
    assert_eq!(event["origin"]["client_ip"], "127.0.0.1");
    assert_eq!(event["origin"]["packet_id"], packet_id.as_str());
    assert_eq!(event["origin"]["delay_ms"], 0);
    assert!(event["origin"]["connection_id"].is_string());
}

#[tokio::test]
async fn query_is_recorded_before_the_response() {
    let a = Replica::start("replica-a").await;
    let session_id = Uuid::new_v4().to_string();
    store_transcript(&a.state, &session_id).await;

    a.http_query(&session_id, 0, "203.0.113.9").await;

    let config = AppConfig::build(Some(CONFIG_FIXTURE.to_string())).unwrap();
    let mut redis = RedisClient::new_from_config(&config.redis).await.unwrap();
    let key = keys::api_events_key(&session_id).unwrap();
    let entries: StreamRangeReply = redis.connection().xrange_all(&key).await.unwrap();
    assert_eq!(entries.ids.len(), 1);
    let data: String = entries.ids[0].get("data").unwrap();
    let event: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(event["replica_id"], "replica-a");
    let ttl: i64 = redis.connection().ttl(&key).await.unwrap();
    assert!(ttl > 0, "event stream has no expiry: {ttl}");
}

#[tokio::test]
async fn mirror_returns_exactly_the_artifacts_the_client_received() {
    let (a, b) = (
        Replica::start("replica-a").await,
        Replica::start("replica-b").await,
    );
    let session_id = Uuid::new_v4().to_string();
    store_transcript(&a.state, &session_id).await;
    let mut mirror = b.mirror(&session_id).await;

    let returned = a.http_query(&session_id, 0, "203.0.113.9").await;
    // A transcript landing in the same time range after the query.
    store_transcript(&a.state, &session_id).await;

    let message = next_json(&mut mirror).await;
    assert_eq!(returned.len(), 1);
    assert_eq!(message["artifacts"].as_array().unwrap().len(), 1);
    // Re-running the query now would return both.
    assert_eq!(a.http_query(&session_id, 0, "203.0.113.9").await.len(), 2);
}

#[tokio::test]
async fn late_client_only_gets_queries_after_it_connects() {
    let a = Replica::start("replica-a").await;
    let session_id = Uuid::new_v4().to_string();
    store_transcript(&a.state, &session_id).await;

    a.http_query(&session_id, 1, "203.0.113.9").await;
    let mut mirror = a.mirror(&session_id).await;
    a.http_query(&session_id, 2, "203.0.113.9").await;

    let message = next_json(&mut mirror).await;
    assert_eq!(message["event"]["request"]["start_ts"], 2);
    assert_quiet(&mut mirror).await;
}

#[tokio::test]
async fn clients_of_one_session_share_a_follower_per_replica() {
    let (a, b) = (
        Replica::start("replica-a").await,
        Replica::start("replica-b").await,
    );
    let session_id = Uuid::new_v4().to_string();
    store_transcript(&a.state, &session_id).await;

    let mut first = b.mirror(&session_id).await;
    let mut second = b.mirror(&session_id).await;
    assert!(b.state.monitor.hub().is_following(&session_id));
    assert!(!a.state.monitor.hub().is_following(&session_id));

    a.http_query(&session_id, 1, "203.0.113.9").await;
    let (one, two) = (next_json(&mut first).await, next_json(&mut second).await);
    assert_eq!(one["id"], two["id"]);

    // The remaining client keeps receiving after the other leaves.
    first.close(None).await.unwrap();
    a.http_query(&session_id, 2, "203.0.113.9").await;
    assert_eq!(
        next_json(&mut second).await["event"]["request"]["start_ts"],
        2
    );

    // A client on another replica starts that replica's own follower.
    let _third = a.mirror(&session_id).await;
    assert!(a.state.monitor.hub().is_following(&session_id));
}

#[tokio::test]
async fn follower_stops_after_last_client_leaves() {
    let a = Replica::start("replica-a").await;
    let session_id = Uuid::new_v4().to_string();
    let mut mirror = a.mirror(&session_id).await;
    assert!(a.state.monitor.hub().is_following(&session_id));

    mirror.close(None).await.unwrap();
    let hub = a.state.monitor.hub();
    let stopped = tokio::time::timeout(Duration::from_secs(5), async {
        while hub.is_following(&session_id) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    assert!(stopped.is_ok(), "follower still running");
}

#[tokio::test]
async fn invalid_session_id_is_rejected() {
    let a = Replica::start("replica-a").await;
    let url = format!("ws://{}/api/monitor/ws?session_id=bad%7Bid", a.addr);
    let err = tokio_tungstenite::connect_async(url).await.unwrap_err();
    assert!(err.to_string().contains("400"), "{err}");
}

#[tokio::test]
async fn quiet_mirror_is_pinged() {
    let a = Replica::start_configured("replica-a", |config| {
        config.websocket.ping_interval_seconds = 1;
    })
    .await;
    let mut mirror = a.mirror(&Uuid::new_v4().to_string()).await;

    let frame = tokio::time::timeout(Duration::from_secs(3), mirror.next())
        .await
        .expect("no ping within 3 s")
        .expect("socket closed")
        .unwrap();
    assert!(
        matches!(frame, Message::Ping(_)),
        "unexpected frame: {frame:?}"
    );
}
