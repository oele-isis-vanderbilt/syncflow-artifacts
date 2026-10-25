//! End-to-end test of `GET /api/sessions/latest`. Needs the test Redis from
//! `tests/fixtures/config.test.toml` (localhost:6378).

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::Value;
use syncflow_artifacts::api::{AppState, router};
use syncflow_artifacts::common::{
    AppConfig, ArtifactsCrud, SessionCrud, SessionRecord, SessionStatus,
};
use syncflow_artifacts::monitor::MonitorHandle;
use syncflow_artifacts::redis::RedisClient;
use syncflow_client::ProjectClient;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;
use uuid::Uuid;

const CONFIG_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/config.test.toml"
);

fn session_record(session_id: &str, started_at: i64) -> SessionRecord {
    SessionRecord {
        session_id: session_id.to_string(),
        status: SessionStatus::Running,
        livekit_server_url: "wss://livekit.test".to_string(),
        participant_id: "listener".to_string(),
        participant_name: None,
        launch_mode: "dispatcher".to_string(),
        started_at,
        ended_at: None,
    }
}

#[tokio::test]
async fn latest_returns_newest_active_session_with_poll_hint() {
    let config = AppConfig::build(Some(CONFIG_FIXTURE.to_string())).unwrap();
    let redis = RedisClient::new_from_config(&config.redis).await.unwrap();
    let session_crud = SessionCrud::new(redis.clone());
    let app = router(AppState {
        session_crud: session_crud.clone(),
        artifacts_crud: ArtifactsCrud::new(redis.clone()),
        syncflow_client: ProjectClient::from(&config.syncflow),
        ws_config: config.websocket.clone(),
        monitor: MonitorHandle::new(
            redis,
            &config.redis,
            config.monitor.clone(),
            CancellationToken::new(),
        ),
    });

    // Far-future start times rank above any other session in the shared test Redis.
    let base = chrono::Utc::now().timestamp_millis() + 10 * 365 * 24 * 3_600_000;
    let (older, newer) = (Uuid::new_v4().to_string(), Uuid::new_v4().to_string());
    for (sid, started_at) in [(&older, base), (&newer, base + 1_000)] {
        session_crud
            .session_started(&session_record(sid, started_at))
            .await
            .unwrap();
    }

    let get_latest = || async {
        let response = app
            .clone()
            .oneshot(
                Request::get("/api/sessions/latest")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let cache = response.headers().get(header::CACHE_CONTROL).cloned();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            cache,
            serde_json::from_slice::<Value>(&body).unwrap(),
        )
    };

    // Served by the latest handler, not `/api/sessions/{session_id}`.
    let (status, cache, body) = get_latest().await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(cache.unwrap(), "max-age=120");
    assert_eq!(body["sessionId"], newer.as_str());
    assert_eq!(body["status"], "running");

    session_crud.session_stopped(&newer, false).await.unwrap();
    let (_, _, body) = get_latest().await;
    assert_eq!(body["sessionId"], older.as_str());

    session_crud.session_stopped(&older, false).await.unwrap();
    let (status, _, body) = get_latest().await;
    if status == StatusCode::NOT_FOUND {
        assert_eq!(body["error"], "No active session");
    } else {
        assert_ne!(body["sessionId"], older.as_str());
    }
}
