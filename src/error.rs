use crate::redis::ClientError;
use config::ConfigError;
use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error(transparent)]
    Redis(#[from] ClientError),

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("Failed to initialize logging: {0}")]
    Logging(String),

    #[error(transparent)]
    Registration(#[from] crate::syncflow::RegistrationError),

    #[error(transparent)]
    Token(#[from] crate::syncflow::TokenError),

    #[error("Failed to launch room task: {0}")]
    Launch(String),
}
