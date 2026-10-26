use std::num::{NonZeroU32, NonZeroUsize};

use config::{Config, ConfigError};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub host: String,
    pub port: u16,
    pub tls: bool,
    pub db: Option<u32>,
    pub unix_socket: Option<String>,
    pub ttl: Option<u64>, // Time-to-live for keys in seconds
}

#[derive(Debug, Clone, Deserialize)]
pub struct SyncFlowConfig {
    pub api_key: String,
    pub api_secret: String,
    pub server_url: String,
    pub project_id: String,
    pub rabbitmq_host: String,
    pub rabbitmq_port: u16,
    pub rabbitmq_username: String,
    pub rabbitmq_password: String,
    pub rabbitmq_vhost: String,
    pub device_name: String,
    pub device_group: String,
    // Free-form note stored with the device registration.
    #[serde(default = "default_device_comments")]
    pub device_comments: Option<String>,
    // LiveKit identity and display name used when joining session rooms.
    #[serde(default = "default_participant_identity")]
    pub participant_identity: String,
    #[serde(default = "default_participant_name")]
    pub participant_name: String,
    #[serde(default)]
    pub topics: Vec<String>,
}

fn default_device_comments() -> Option<String> {
    Some("Device registered by SyncFlow Artifacts Listener".to_string())
}

fn default_participant_identity() -> String {
    "rmq-listener-syncflow-artifacts".to_string()
}

fn default_participant_name() -> String {
    "SyncFlow Artifacts Listener".to_string()
}

impl SyncFlowConfig {
    pub fn build(config_file: Option<String>) -> Result<Self, ConfigError> {
        let location = config_file.unwrap_or_else(|| "config.toml".to_string());
        let settings = Config::builder()
            .add_source(config::File::with_name(&location))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?;

        settings.get::<Self>("syncflow")
    }
}

impl RedisConfig {
    pub fn build(config_file: Option<String>) -> Result<Self, ConfigError> {
        let location = config_file.unwrap_or_else(|| "config.toml".to_string());
        let settings = Config::builder()
            .add_source(config::File::with_name(&location))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?;

        settings.get::<Self>("redis")
    }
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            username: None,
            password: None,
            host: "localhost".to_string(),
            port: 6379,
            tls: false,
            db: None,
            unix_socket: None,
            ttl: None,
        }
    }
}

/// Configuration for Redis Streams session distribution.
#[derive(Debug, Clone, Deserialize)]
pub struct StreamConfig {
    /// Redis stream key for sessions.
    #[serde(default = "default_stream_key")]
    pub stream_key: String,
    /// Consumer group name.
    #[serde(default = "default_consumer_group")]
    pub consumer_group: String,
    /// Block timeout when claiming sessions (ms).
    #[serde(default = "default_block_timeout")]
    pub block_timeout_ms: u64,
}

fn default_stream_key() -> String {
    "sessions:stream".to_string()
}

fn default_consumer_group() -> String {
    "stream-workers".to_string()
}

fn default_block_timeout() -> u64 {
    30_000
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            stream_key: default_stream_key(),
            consumer_group: default_consumer_group(),
            block_timeout_ms: default_block_timeout(),
        }
    }
}

/// Configuration for the WebSocket artifact query endpoint (`/api/artifacts/ws`).
#[derive(Debug, Clone, Deserialize)]
pub struct WebSocketConfig {
    /// Default wait after a request is received before it is queried (ms).
    #[serde(default = "default_ws_delay_ms")]
    pub delay_ms: u64,
    /// Upper bound for a per-message `delay_ms` override (ms).
    #[serde(default = "default_ws_max_delay_ms")]
    pub max_delay_ms: u64,
    /// Capacity of the per-connection request queue.
    #[serde(default = "default_ws_queue_capacity")]
    pub queue_capacity: NonZeroUsize,
    /// Maximum requests a single connection processes concurrently.
    #[serde(default = "default_ws_max_in_flight")]
    pub max_in_flight: NonZeroUsize,
    /// Seconds between server pings on idle-prone sockets (artifact and monitor); 0 disables.
    #[serde(default = "default_ws_ping_interval_seconds")]
    pub ping_interval_seconds: u64,
}

fn default_ws_delay_ms() -> u64 {
    250
}

fn default_ws_max_delay_ms() -> u64 {
    10_000
}

fn default_ws_queue_capacity() -> NonZeroUsize {
    NonZeroUsize::new(64).unwrap()
}

fn default_ws_max_in_flight() -> NonZeroUsize {
    NonZeroUsize::new(16).unwrap()
}

fn default_ws_ping_interval_seconds() -> u64 {
    30
}

impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            delay_ms: default_ws_delay_ms(),
            max_delay_ms: default_ws_max_delay_ms(),
            queue_capacity: default_ws_queue_capacity(),
            max_in_flight: default_ws_max_in_flight(),
            ping_interval_seconds: default_ws_ping_interval_seconds(),
        }
    }
}

pub fn default_active_sessions_polling_interval() -> NonZeroU32 {
    NonZeroU32::new(60).unwrap()
}

pub fn default_active_sessions_polling_backoff() -> NonZeroU32 {
    NonZeroU32::new(60).unwrap()
}

pub fn default_active_sessions_polling_jitter() -> NonZeroU32 {
    NonZeroU32::new(10).unwrap()
}

/// Configuration for query traffic mirroring (`GET /api/monitor/ws`).
#[derive(Debug, Clone, Deserialize)]
pub struct MonitorConfig {
    /// Record every artifact query to its session's event stream and serve the mirror.
    #[serde(default = "default_monitor_enabled")]
    pub enabled: bool,
    /// Approximate cap on entries kept per session event stream (`XADD MAXLEN ~`).
    #[serde(default = "default_monitor_stream_maxlen")]
    pub stream_maxlen: usize,
    /// Expiry of a session event stream, refreshed on every write (seconds).
    #[serde(default = "default_monitor_stream_ttl_seconds")]
    pub stream_ttl_seconds: u64,
    /// Messages buffered per watched session per replica before a slow client lags.
    #[serde(default = "default_monitor_broadcast_capacity")]
    pub broadcast_capacity: NonZeroUsize,
    /// How long a follower blocks on `XREAD` before checking for idle (ms).
    #[serde(default = "default_monitor_block_ms")]
    pub block_ms: u64,
    /// Take the client IP from `X-Forwarded-For` (set this behind a load balancer).
    #[serde(default)]
    pub trust_forwarded_for: bool,
    /// Name of this replica in events; defaults to `$HOSTNAME`, else a random id.
    #[serde(default)]
    pub replica_id: Option<String>,
}

fn default_monitor_enabled() -> bool {
    true
}

fn default_monitor_stream_maxlen() -> usize {
    1000
}

fn default_monitor_stream_ttl_seconds() -> u64 {
    14_400
}

fn default_monitor_broadcast_capacity() -> NonZeroUsize {
    NonZeroUsize::new(256).unwrap()
}

fn default_monitor_block_ms() -> u64 {
    5000
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            enabled: default_monitor_enabled(),
            stream_maxlen: default_monitor_stream_maxlen(),
            stream_ttl_seconds: default_monitor_stream_ttl_seconds(),
            broadcast_capacity: default_monitor_broadcast_capacity(),
            block_ms: default_monitor_block_ms(),
            trust_forwarded_for: false,
            replica_id: None,
        }
    }
}

/// Determines how room tasks are launched.
#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    /// Run rooms as in-process tokio tasks (current behavior).
    /// Best for high throughput, low latency, shared resources.
    #[default]
    Dispatcher,
    /// Spawn rooms as local subprocesses.
    /// Best for development and testing.
    Process,
    /// Launch rooms as ECS Fargate tasks.
    /// Best for production with isolated, scalable room tasks.
    Ecs,
    /// Publish sessions to Redis Stream for workers to claim.
    /// Best for scaling workers independently (ECS, Kubernetes).
    Stream,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrchestratorConfig {
    /// How to launch room tasks. Defaults to "dispatcher" (in-process).
    #[serde(default)]
    pub launch_mode: LaunchMode,
    #[serde(default)]
    pub enqueue_active_sessions: bool,
    #[serde(default = "default_active_sessions_polling_interval")]
    pub active_sessions_polling_interval: NonZeroU32,
    #[serde(default = "default_active_sessions_polling_backoff")]
    pub active_sessions_polling_backoff: NonZeroU32,
    #[serde(default = "default_active_sessions_polling_jitter")]
    pub active_sessions_polling_jitter: NonZeroU32,
}

impl Default for OrchestratorConfig {
    fn default() -> Self {
        Self {
            launch_mode: LaunchMode::default(),
            enqueue_active_sessions: false,
            active_sessions_polling_interval: default_active_sessions_polling_interval(),
            active_sessions_polling_backoff: default_active_sessions_polling_backoff(),
            active_sessions_polling_jitter: default_active_sessions_polling_jitter(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct S3Config {
    pub access_key: String,
    pub secret_key: String,
    pub region: String,
    pub bucket_name: String,
}

impl S3Config {
    pub fn build(config_file: Option<String>) -> Result<Self, ConfigError> {
        let location = config_file.unwrap_or_else(|| "config.toml".to_string());
        let settings = Config::builder()
            .add_source(config::File::with_name(&location))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?;

        settings.get::<Self>("s3")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub redis: RedisConfig,
    pub syncflow: SyncFlowConfig,
    // Could be using IAM roles or other means of authentication, so this is optional.
    pub s3: Option<S3Config>,
    pub host: String,
    pub port: u16,
    pub workers: usize,
    // Capacity of the in-process session queue between the listener and the dispatcher.
    #[serde(default = "default_queue_capacity")]
    pub queue_capacity: NonZeroUsize,
    // Maximum number of rooms the dispatcher runs concurrently.
    #[serde(default = "default_max_concurrent_rooms")]
    pub max_concurrent_rooms: NonZeroUsize,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub orchestrator: OrchestratorConfig,
    /// Redis Streams configuration for stream-based launching.
    #[serde(default)]
    pub stream: StreamConfig,
    /// WebSocket artifact query configuration.
    #[serde(default)]
    pub websocket: WebSocketConfig,
    /// Query traffic mirroring (`/api/monitor/ws`) configuration.
    #[serde(default)]
    pub monitor: MonitorConfig,
}

fn default_queue_capacity() -> NonZeroUsize {
    NonZeroUsize::new(100).unwrap()
}

fn default_max_concurrent_rooms() -> NonZeroUsize {
    NonZeroUsize::new(100).unwrap()
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Json,
    Pretty,
    Compact,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    // EnvFilter directive, e.g. "info,livekit=warn". RUST_LOG takes precedence when set.
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "default_log_format")]
    pub format: LogFormat,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            format: default_log_format(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_format() -> LogFormat {
    LogFormat::Json
}

impl AppConfig {
    pub fn build(config_file: Option<String>) -> Result<Self, ConfigError> {
        let location = config_file.unwrap_or_else(|| "config.toml".to_string());
        let settings = Config::builder()
            .add_source(config::File::with_name(&location))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?;

        settings.try_deserialize::<Self>()
    }
}
