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
