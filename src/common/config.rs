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

pub fn default_active_sessions_polling_interval() -> NonZeroU32 {
    NonZeroU32::new(60).unwrap()
}

pub fn default_active_sessions_polling_backoff() -> NonZeroU32 {
    NonZeroU32::new(60).unwrap()
}

pub fn default_active_sessions_polling_jitter() -> NonZeroU32 {
    NonZeroU32::new(10).unwrap()
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrchestratorConfig {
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
