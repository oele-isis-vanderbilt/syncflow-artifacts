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

    #[error(transparent)]
    SyncFlowSessionListener(#[from] crate::syncflow::SyncFlowSessionListenerError),
}
