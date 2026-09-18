use crate::{
    common::{AppConfig, SyncFlowConfig},
    error::AppError,
};
use rand::{rng, RngExt, distr::Alphanumeric};
use syncflow_client::ProjectClient;
use syncflow_shared::device_models::{DeviceRegisterRequest, DeviceResponse, NewSessionMessage};
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
enum ConsumerExit {
    CancelledByUser,
    StreamEnded,
}

#[derive(Debug, Clone)]
pub struct RegistrationInfo {
    pub id: String,
    pub name: String,
    pub session_notification_exchange_name: String,
    pub session_notification_binding_key: String,
}

#[derive(Debug, Clone)]
pub enum SessionListenerStatus {
    Idle,
    Active,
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

#[derive(Debug)]
pub struct RMQTaskHandle {
    pub task: tokio::task::JoinHandle<()>,
    pub session_tx: tokio::sync::broadcast::Sender<ClonableNewSessionMessage>,
    pub cancel: CancellationToken,
}

fn random_string(len: usize) -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

#[derive(Debug)]
pub struct SyncFlowSessionListener {
    client: ProjectClient,
    registration_info: Option<RegistrationInfo>,
    config: SyncFlowConfig,
    status: SessionListenerStatus,
    rmq_task_handle: Option<RMQTaskHandle>,
}

impl SyncFlowSessionListener {
    pub fn new(config: &SyncFlowConfig) -> Self {
        let client: ProjectClient = config.clone().into();

        Self {
            client,
            registration_info: None,
            config: config.clone(),
            status: SessionListenerStatus::Idle,
            rmq_task_handle: None,
        }
    }

    pub async fn initialize(&mut self) -> Result<(), AppError> {
        if matches!(self.status, SessionListenerStatus::Active) {
            // return Err(SyncFlowPublisherError::NotIntialized(
            //     "SessionListener is already active".into(),
            // ));
        }
        let client: ProjectClient = self.config.into();

        let device_registration = client
            .register_device(&DeviceRegisterRequest {
                name: self.config.device_name,
                group: self.config.syncflow.device_group,
                comments: Some("Device registered by SyncFlow Artifacts Listener".to_string()),
            })
            .await?;

        self.registration_info = Some(RegistrationInfo {
            id: device_registration.id,
            name: device_registration.name,
            session_notification_exchange_name: device_registration.session_notification_exchange_name.unwrap(),
            session_notification_binding_key: device_registration.session_notification_binding_key.unwrap(),
        });

        let cancel = CancellationToken::new();
        let cancel_child = cancel.child_token();
        let (tx, _) = tokio::sync::broadcast::channel::<ClonableNewSessionMessage>(100);
        let tx_clone = tx.clone();

        let rabbitmq_host = self.config.rabbitmq_host.clone();
        let rabbitmq_port = self.config.rabbitmq_port;
        let rabbitmq_username = self.config.rabbitmq_username.clone();
        let rabbitmq_password = self.config.rabbitmq_password.clone();
        let rabbitmq_vhost = self.config.rabbitmq_vhost.clone();
        let exchange_name = self
            .registration_info
            .session_notification_exchange_name
            .clone();
        let binding_key = self
            .registration_info
            .session_notification_binding_key
            .clone();

        let task = tokio::spawn(async move {
            Self::run_forever(
                rabbitmq_host,
                rabbitmq_port,
                rabbitmq_username,
                rabbitmq_password,
                rabbitmq_vhost,
                exchange_name,
                binding_key,
                tx_clone,
                cancel_child,
            )
            .await;
        });

        self.rmq_task_handle = Some(RMQTaskHandle {
            task,
            session_tx: tx,
            cancel: cancel,
        });
        self.status = SessionListenerStatus::Active;
        Ok(())
    }
}

impl SyncFlowSessionListener {
    async fn run_forever(
        rabbitmq_host: String,
        rabbitmq_port: u16,
        rabbitmq_username: String,
        rabbitmq_password: String,
        rabbitmq_vhost: String,
        exchange_name: String,
        binding_key: String,
        tx_clone: tokio::sync::broadcast::Sender<ClonableNewSessionMessage>,
        cancel: CancellationToken,
    ) {
        let mut backoff = std::time::Duration::from_millis(500);

        loop {
            if cancel.is_cancelled() {
                break;
            }

            match Self::run_once(
                &rabbitmq_host,
                rabbitmq_port,
                &rabbitmq_username,
                &rabbitmq_password,
                &rabbitmq_vhost,
                &exchange_name,
                &binding_key,
                tx_clone.clone(),
                cancel.clone(),
            )
            .await
            {
                Ok(ConsumerExit::CancelledByUser) => {
                    println!("Consumer stopped by cancel signal.");
                    break;
                }
                Ok(ConsumerExit::StreamEnded) => {
                    println!(
                        "Consumer stream ended (server cancel / channel closed). Reconnecting…"
                    );
                }
                Err(e) => {
                    eprintln!("Consumer error: {e}. Reconnecting…");
                }
            }

            tokio::time::sleep(backoff).await;
            backoff = std::cmp::min(backoff * 2, std::time::Duration::from_secs(30));
        }
    }

    async fn run_once(
        host: &str,
        port: u16,
        username: &str,
        password: &str,
        vhost: &str,
        exchange_name: &str,
        binding_key: &str,
        tx_clone: tokio::sync::broadcast::Sender<ClonableNewSessionMessage>,
        cancel_rx: CancellationToken,
    ) -> Result<ConsumerExit, SyncFlowPublisherError> {
        let connection =
            Self::create_connection_with_heartbeat(host, port, username, password, vhost, 30)
                .await?;

        let channel = connection.open_channel(None).await?;

        let queue_declare_args = QueueDeclareArguments::default()
            .exclusive(true)
            .auto_delete(true)
            .finish();

        let (queue_name, _, _) = channel
            .queue_declare(queue_declare_args)
            .await?
            .ok_or_else(|| {
                SyncFlowPublisherError::NotIntialized("queue_declare returned None".into())
            })?;

        channel
            .queue_bind(QueueBindArguments::new(
                &queue_name,
                exchange_name,
                binding_key,
            ))
            .await?;

        let consume_args = BasicConsumeArguments::new(
            &queue_name,
            &format!("session_listener_{}", random_string(8)),
        )
        .manual_ack(false)
        .finish();

        let (_ctag, mut rx) = channel.basic_consume_rx(consume_args).await?;

        println!("Session listener started; waiting for messages on queue '{queue_name}' …");

        loop {
            tokio::select! {
                biased;

                _ = cancel_rx.cancelled() => {
                    println!("Cancel signal received; closing channel/connection.");
                    let _ = channel.close().await;
                    let _ = connection.close().await;
                    return Ok(ConsumerExit::CancelledByUser);
                }

                maybe_msg = rx.recv() => {
                    match maybe_msg {
                        Some(delivery) => {
                            if let Some(body) = delivery.content {
                                match serde_json::from_slice::<NewSessionMessage>(&body) {
                                    Ok(ns) => {
                                        let _ = tx_clone.send(ns.into());
                                    }
                                    Err(e) => eprintln!("Failed to parse message: {e}"),
                                }
                            } else {
                                eprintln!("Received a delivery with no content.");
                            }
                        }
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
}
