use thiserror::Error;

use std::future::Future;
use std::sync::RwLock;

use tokio::sync::{Mutex, mpsc};

use crate::common::{Claim, ClaimToken, NewSyncFlowSession};

#[derive(Error, Debug)]
pub enum QueueError {
    #[error("Queue is closed")]
    Closed,
    #[error("Queue backend error: {0}")]
    Backend(String),
}

pub trait SessionQueue<T, E>: Send + Sync + 'static {
    fn push(&self, session: T) -> impl Future<Output = Result<(), QueueError>> + Send;
    fn pull(&self) -> impl Future<Output = Result<E, QueueError>> + Send;
    fn ack(&self, claim: &E) -> impl Future<Output = Result<(), QueueError>> + Send;
    fn nack(&self, claim: E) -> impl Future<Output = Result<(), QueueError>> + Send;
}

pub struct InProcessSessionQueue {
    tx: RwLock<Option<mpsc::Sender<NewSyncFlowSession>>>,
    rx: Mutex<mpsc::Receiver<NewSyncFlowSession>>,
}

impl InProcessSessionQueue {
    pub fn new(capacity: usize) -> Self {
        let (tx, rx) = mpsc::channel(capacity);
        Self {
            tx: RwLock::new(Some(tx)),
            rx: Mutex::new(rx),
        }
    }
}

impl SessionQueue<NewSyncFlowSession, Claim> for InProcessSessionQueue {
    fn push(
        &self,
        session: NewSyncFlowSession,
    ) -> impl Future<Output = Result<(), QueueError>> + Send {
        let tx = self.tx.read().unwrap().clone();
        async move {
            match tx {
                Some(tx) => tx.send(session).await.map_err(|_| QueueError::Closed),
                None => Err(QueueError::Closed),
            }
        }
    }

    async fn pull(&self) -> Result<Claim, QueueError> {
        let mut rx = self.rx.lock().await;
        match rx.recv().await {
            Some(session) => Ok(Claim {
                session,
                token: ClaimToken::InProcess,
            }),
            None => Err(QueueError::Closed),
        }
    }

    async fn ack(&self, _claim: &Claim) -> Result<(), QueueError> {
        Ok(())
    }

    async fn nack(&self, _claim: Claim) -> Result<(), QueueError> {
        Ok(())
    }
}
