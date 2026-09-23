use tracing_subscriber::{EnvFilter, fmt};

use crate::common::{LogFormat, LoggingConfig};
use crate::error::AppError;

/// Installs the global tracing subscriber. `RUST_LOG`, when set, overrides `cfg.level`.
pub fn init(cfg: &LoggingConfig) -> Result<(), AppError> {
    let filter = match std::env::var(EnvFilter::DEFAULT_ENV) {
        Ok(directive) if !directive.is_empty() => EnvFilter::try_new(directive),
        _ => EnvFilter::try_new(&cfg.level),
    }
    .map_err(|e| AppError::Logging(e.to_string()))?;

    let builder = fmt().with_env_filter(filter);

    match cfg.format {
        LogFormat::Json => builder
            .json()
            .with_current_span(true)
            .with_span_list(false)
            .try_init(),
        LogFormat::Pretty => builder.pretty().try_init(),
        LogFormat::Compact => builder.compact().try_init(),
    }
    .map_err(|e| AppError::Logging(e.to_string()))
}
