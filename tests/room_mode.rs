use std::process::Command;

/// Room mode must reuse the subscriber installed by `main` instead of panicking on a second init.
#[test]
fn room_mode_does_not_panic_on_logging_init() {
    let dir = std::env::temp_dir().join(format!("room-mode-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    std::fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/config.test.toml"
        ),
        dir.join("config.toml"),
    )
    .expect("copy config fixture");

    // Nothing listens on port 1, so the room task fails fast on its Redis connection.
    let output = Command::new(env!("CARGO_BIN_EXE_syncflow-artifacts"))
        .arg("room")
        .current_dir(&dir)
        .env("SESSION_ID", "test-session")
        .env("LIVEKIT_URL", "wss://example.invalid")
        .env("LIVEKIT_ROOM", "test-room")
        .env("LIVEKIT_TOKEN", "fake-token")
        .env("PARTICIPANT_ID", "bot")
        .env("APP__REDIS__HOST", "127.0.0.1")
        .env("APP__REDIS__PORT", "1")
        .output()
        .expect("run room mode");

    let _ = std::fs::remove_dir_all(&dir); // best-effort cleanup

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("panicked"), "room mode panicked: {stderr}");
    assert!(
        stdout.contains("room task starting"),
        "room task never started: {stdout}{stderr}"
    );
    assert_eq!(output.status.code(), Some(1));
}
