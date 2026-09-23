use std::sync::Arc;

use amqprs::{
    channel::{BasicConsumeArguments, QueueBindArguments, QueueDeclareArguments},
    connection::{Connection, OpenConnectionArguments},
    tls::TlsAdaptor,
};
use rand::{RngExt, distr::Alphanumeric, rng};
use syncflow_shared::device_models::NewSessionMessage;
use thiserror::Error;
use tokio_util::sync::CancellationToken;

use crate::common::{Claim, NewSyncFlowSession, SessionQueue, SyncFlowConfig};
use crate::syncflow::{SessionNotificationBinding, SessionTokenProvider};

#[derive(Debug, Error)]
pub enum SyncFlowSessionListenerError {
    #[error("RabbitMQ queue declaration returned no queue")]
    QueueNotDeclared,

    #[error(transparent)]
    AMQP(#[from] amqprs::error::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Debug)]
enum ConsumerExit {
    CancelledByUser,
    StreamEnded,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClonableNewSessionMessage {
    pub session_id: String,
    pub session_name: String,
}

impl From<NewSessionMessage> for ClonableNewSessionMessage {
    fn from(msg: NewSessionMessage) -> Self {
        Self {
            session_id: msg.session_id,
            session_name: msg.session_name,
        }
    }
}

impl From<ClonableNewSessionMessage> for NewSessionMessage {
    fn from(msg: ClonableNewSessionMessage) -> Self {
        Self {
            session_id: msg.session_id,
            session_name: msg.session_name,
        }
    }
}

fn random_string(len: usize) -> String {
    rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

#[derive(Debug, Clone)]
struct RabbitMqParams {
    host: String,
    port: u16,
    username: String,
    password: String,
    vhost: String,
}

impl From<&SyncFlowConfig> for RabbitMqParams {
    fn from(config: &SyncFlowConfig) -> Self {
        Self {
            host: config.rabbitmq_host.clone(),
            port: config.rabbitmq_port,
            username: config.rabbitmq_username.clone(),
            password: config.rabbitmq_password.clone(),
            vhost: config.rabbitmq_vhost.clone(),
        }
    }
}

/// Consumes new-session notifications from RabbitMQ, turns each into a joinable
/// session via the token provider and pushes it onto the session queue.
///
/// Device registration happens before this is constructed; the listener only needs
/// the resulting notification binding.
pub struct SyncFlowSessionListener<Q, T> {
    rabbitmq: RabbitMqParams,
    binding: SessionNotificationBinding,
    queue: Arc<Q>,
    tokens: Arc<T>,
}

impl<Q, T> SyncFlowSessionListener<Q, T>
where
    Q: SessionQueue<NewSyncFlowSession, Claim>,
    T: SessionTokenProvider,
{
    pub fn new(
        config: &SyncFlowConfig,
        binding: SessionNotificationBinding,
        queue: Arc<Q>,
        tokens: Arc<T>,
    ) -> Self {
        Self {
            rabbitmq: config.into(),
            binding,
            queue,
            tokens,
        }
    }

    /// Consumes until `cancel` fires, reconnecting with exponential backoff.
    #[tracing::instrument(
        name = "session_listener",
        skip_all,
        fields(exchange = %self.binding.exchange_name)
    )]
    pub async fn run(self, cancel: CancellationToken) {
        let mut backoff = std::time::Duration::from_millis(500);

        loop {
            if cancel.is_cancelled() {
                break;
            }

            match self.run_once(&cancel).await {
                Ok(ConsumerExit::CancelledByUser) => {
                    tracing::info!("consumer stopped by cancel signal");
                    break;
                }
                Ok(ConsumerExit::StreamEnded) => {
                    tracing::warn!(
                        backoff_ms = backoff.as_millis() as u64,
                        "consumer stream ended (server cancel / channel closed), reconnecting"
                    );
                }
                Err(e) => {
                    tracing::error!(
                        error = %e,
                        backoff_ms = backoff.as_millis() as u64,
                        "consumer error, reconnecting"
                    );
                }
            }

            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = tokio::time::sleep(backoff) => {}
            }
            backoff = std::cmp::min(backoff * 2, std::time::Duration::from_secs(30));
        }
    }

    async fn create_connection_with_heartbeat(
        params: &RabbitMqParams,
        heartbeat_secs: u16,
    ) -> Result<Connection, SyncFlowSessionListenerError> {
        let tls = TlsAdaptor::without_client_auth(None, params.host.clone())?;
        let args = OpenConnectionArguments::new(
            &params.host,
            params.port,
            &params.username,
            &params.password,
        )
        .virtual_host(&params.vhost)
        .tls_adaptor(tls)
        .heartbeat(heartbeat_secs)
        .finish();

        Ok(Connection::open(&args).await?)
    }

    async fn run_once(
        &self,
        cancel: &CancellationToken,
    ) -> Result<ConsumerExit, SyncFlowSessionListenerError> {
        let connection = Self::create_connection_with_heartbeat(&self.rabbitmq, 30).await?;

        let channel = connection.open_channel(None).await?;

        let queue_declare_args = QueueDeclareArguments::default()
            .exclusive(true)
            .auto_delete(true)
            .finish();

        let (queue_name, _, _) = channel
            .queue_declare(queue_declare_args)
            .await?
            .ok_or(SyncFlowSessionListenerError::QueueNotDeclared)?;

        channel
            .queue_bind(QueueBindArguments::new(
                &queue_name,
                &self.binding.exchange_name,
                &self.binding.binding_key,
            ))
            .await?;

        let consume_args = BasicConsumeArguments::new(
            &queue_name,
            &format!("session_listener_{}", random_string(8)),
        )
        .manual_ack(false)
        .finish();

        let (_ctag, mut rx) = channel.basic_consume_rx(consume_args).await?;

        tracing::info!(queue = %queue_name, "session listener started, waiting for messages");

        loop {
            tokio::select! {
                biased;

                _ = cancel.cancelled() => {
                    tracing::info!("cancel signal received, closing channel and connection");
                    let _ = channel.close().await;
                    let _ = connection.close().await;
                    return Ok(ConsumerExit::CancelledByUser);
                }

                maybe_msg = rx.recv() => {
                    match maybe_msg {
                        Some(delivery) => match delivery.content {
                            Some(body) => self.handle_message(&body).await,
                            None => tracing::warn!("received a delivery with no content"),
                        },
                        None => {
                            let _ = channel.close().await;
                            let _ = connection.close().await;
                            return Ok(ConsumerExit::StreamEnded);
                        }
                    }
                }
            }
        }
    }

    /// Failures here are per-message: they are logged and the consumer keeps running.
    async fn handle_message(&self, body: &[u8]) {
        let message = match serde_json::from_slice::<NewSessionMessage>(body) {
            Ok(message) => message,
            Err(e) => {
                tracing::warn!(error = %e, "failed to parse message");
                return;
            }
        };

        tracing::info!(session_id = %message.session_id, "received new session");

        let session = match self.tokens.issue(&message).await {
            Ok(session) => session,
            Err(e) => {
                tracing::error!(
                    session_id = %message.session_id,
                    error = %e,
                    "failed to issue session token, skipping session"
                );
                return;
            }
        };

        if let Err(e) = self.queue.push(session).await {
            tracing::error!(
                session_id = %message.session_id,
                error = %e,
                "failed to enqueue session"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::InProcessSessionQueue;
    use crate::syncflow::TokenError;

    struct FakeTokens {
        fail: bool,
    }

    impl SessionTokenProvider for FakeTokens {
        async fn issue(
            &self,
            message: &NewSessionMessage,
        ) -> Result<NewSyncFlowSession, TokenError> {
            if self.fail {
                return Err(TokenError::MissingServerUrl(message.session_id.clone()));
            }
            Ok(NewSyncFlowSession {
                session_id: message.session_id.clone(),
                livekit_server_url: "wss://livekit.invalid".to_string(),
                join_token: format!("token-for-{}", message.session_name),
                participant_id: "listener".to_string(),
                participant_name: None,
            })
        }
    }

    fn listener(fail: bool) -> SyncFlowSessionListener<InProcessSessionQueue, FakeTokens> {
        SyncFlowSessionListener {
            rabbitmq: RabbitMqParams {
                host: String::new(),
                port: 0,
                username: String::new(),
                password: String::new(),
                vhost: String::new(),
            },
            binding: SessionNotificationBinding {
                exchange_name: "exchange".to_string(),
                binding_key: "key".to_string(),
            },
            queue: Arc::new(InProcessSessionQueue::new(4)),
            tokens: Arc::new(FakeTokens { fail }),
        }
    }

    async fn queued(
        listener: &SyncFlowSessionListener<InProcessSessionQueue, FakeTokens>,
    ) -> Option<Claim> {
        tokio::time::timeout(std::time::Duration::from_millis(50), listener.queue.pull())
            .await
            .ok()
            .map(|claim| claim.unwrap())
    }

    #[tokio::test]
    async fn issued_session_is_enqueued() {
        let listener = listener(false);
        listener
            .handle_message(br#"{"sessionId": "s1", "sessionName": "room-1"}"#)
            .await;

        let claim = queued(&listener).await.expect("session should be queued");
        assert_eq!(claim.session.session_id, "s1");
        assert_eq!(claim.session.join_token, "token-for-room-1");
    }

    #[tokio::test]
    async fn token_failure_skips_session() {
        let listener = listener(true);
        listener
            .handle_message(br#"{"sessionId": "s1", "sessionName": "room-1"}"#)
            .await;

        assert!(queued(&listener).await.is_none());
    }

    #[tokio::test]
    async fn malformed_message_is_skipped() {
        let listener = listener(false);
        listener.handle_message(b"not json").await;

        assert!(queued(&listener).await.is_none());
    }
}
