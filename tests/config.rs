use config::{Config, File, FileFormat};
use syncflow_artifacts::common::{AppConfig, LogFormat};

const ROOT: &str = r#"
host = "0.0.0.0"
port = 3000
workers = 4
"#;

// Kept separate so `extra` can add top-level keys before any table header.
const TABLES: &str = r#"
[redis]
host = "localhost"
port = 6379
tls = false

[syncflow]
api_key = "key"
api_secret = "secret"
server_url = "https://example.invalid"
project_id = "project"
rabbitmq_host = "localhost"
rabbitmq_port = 5671
rabbitmq_username = "user"
rabbitmq_password = "password"
rabbitmq_vhost = "vhost"
device_name = "device"
device_group = "group"
"#;

fn parse(extra: &str) -> Result<AppConfig, config::ConfigError> {
    Config::builder()
        .add_source(File::from_str(
            &format!("{ROOT}\n{extra}\n{TABLES}"),
            FileFormat::Toml,
        ))
        .build()?
        .try_deserialize()
}

#[test]
fn defaults_apply_without_optional_sections() {
    let cfg = parse("").unwrap();
    assert_eq!(cfg.queue_capacity.get(), 100);
    assert_eq!(cfg.max_concurrent_rooms.get(), 100);
    assert_eq!(cfg.logging.level, "info");
    assert_eq!(cfg.logging.format, LogFormat::Json);
}

#[test]
fn device_comments_default_and_override() {
    let cfg = parse("").unwrap();
    assert_eq!(
        cfg.syncflow.device_comments.as_deref(),
        Some("Device registered by SyncFlow Artifacts Listener")
    );

    let with_comment = Config::builder()
        .add_source(File::from_str(
            &format!("{ROOT}\n{TABLES}\ndevice_comments = \"lab rig 3\""),
            FileFormat::Toml,
        ))
        .build()
        .unwrap()
        .try_deserialize::<AppConfig>()
        .unwrap();
    assert_eq!(
        with_comment.syncflow.device_comments.as_deref(),
        Some("lab rig 3")
    );
}

#[test]
fn participant_identity_default_and_override() {
    let cfg = parse("").unwrap();
    assert_eq!(
        cfg.syncflow.participant_identity,
        "rmq-listener-syncflow-artifacts"
    );
    assert_eq!(cfg.syncflow.participant_name, "SyncFlow Artifacts Listener");

    let overridden = Config::builder()
        .add_source(File::from_str(
            &format!(
                "{ROOT}\n{TABLES}\nparticipant_identity = \"recorder-1\"\nparticipant_name = \"Recorder\""
            ),
            FileFormat::Toml,
        ))
        .build()
        .unwrap()
        .try_deserialize::<AppConfig>()
        .unwrap();
    assert_eq!(overridden.syncflow.participant_identity, "recorder-1");
    assert_eq!(overridden.syncflow.participant_name, "Recorder");
}

#[test]
fn logging_section_is_read() {
    let cfg = parse("[logging]\nlevel = \"debug,livekit=warn\"\nformat = \"pretty\"").unwrap();
    assert_eq!(cfg.logging.level, "debug,livekit=warn");
    assert_eq!(cfg.logging.format, LogFormat::Pretty);
}

#[test]
fn partial_logging_section_uses_defaults() {
    let cfg = parse("[logging]\nformat = \"compact\"").unwrap();
    assert_eq!(cfg.logging.level, "info");
    assert_eq!(cfg.logging.format, LogFormat::Compact);
}

#[test]
fn invalid_log_format_is_rejected() {
    assert!(parse("[logging]\nformat = \"xml\"").is_err());
}

#[test]
fn zero_limits_are_rejected() {
    assert!(parse("queue_capacity = 0").is_err());
    assert!(parse("max_concurrent_rooms = 0").is_err());
}

#[test]
fn example_config_is_complete_and_valid() {
    let cfg = Config::builder()
        .add_source(File::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/config.toml.example"),
            FileFormat::Toml,
        ))
        .build()
        .unwrap()
        .try_deserialize::<AppConfig>()
        .unwrap();
    assert!(cfg.s3.is_some());
    assert_eq!(cfg.logging.format, LogFormat::Json);
}

#[test]
fn websocket_defaults_and_partial_override() {
    let cfg = parse("").unwrap();
    assert_eq!(cfg.websocket.delay_ms, 250);
    assert_eq!(cfg.websocket.max_delay_ms, 10_000);
    assert_eq!(cfg.websocket.queue_capacity.get(), 64);
    assert_eq!(cfg.websocket.max_in_flight.get(), 16);

    let cfg = parse("[websocket]\ndelay_ms = 1000").unwrap();
    assert_eq!(cfg.websocket.delay_ms, 1000);
    assert_eq!(cfg.websocket.max_delay_ms, 10_000);

    assert!(parse("[websocket]\nmax_in_flight = 0").is_err());
}
