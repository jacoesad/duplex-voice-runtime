use std::collections::HashMap;
use std::sync::Arc;

use thiserror::Error;
use tokio::sync::{mpsc, oneshot};
use tokio::task::{AbortHandle, JoinError, JoinHandle, JoinSet};

use crate::delivery::{
    DeliveryCandidate, DeliveryConfirmation, DeliveryError, DeliveryHandle, DeliveryRequest,
};
use crate::dialog::{DialogEngine, DialogError, DialogOutput, DialogRequest, DialogSnapshot};
use crate::domain::{
    DeliveryIdentity, DialogIdentity, Generation, InputRevision, MainRound, RequestId, SessionId,
};
use crate::history::{DeliveredExchange, DeliveredHistory, HistorySnapshot};

const ACTOR_QUEUE_CAPACITY: usize = 32;
const DELIVERY_REQUEST_QUEUE_CAPACITY: usize = 8;
const MAX_MODEL_TASKS: usize = 16;
const MAX_PENDING_DELIVERIES: usize = 32;

pub struct SessionActor;

impl SessionActor {
    /// Starts one state-owning session with an injected dialog engine.
    ///
    /// The returned [`DeliveryHandle`] is the boundary used by either a test
    /// driver or a real playback/transport adapter.
    ///
    /// ```no_run
    /// use duplex_voice_runtime::{
    ///     DeterministicDialogEngine, SessionActor, SessionId,
    /// };
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let (session, mut delivery, task) = SessionActor::spawn(
    ///     SessionId::new(1),
    ///     DeterministicDialogEngine::default(),
    /// );
    ///
    /// session.submit_text("hello").await?;
    /// let candidate = delivery.next_candidate().await?;
    /// delivery.confirm(candidate.identity()).await?;
    /// session.shutdown().await?;
    /// task.wait().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn spawn<E>(
        session_id: SessionId,
        dialog_engine: E,
    ) -> (SessionHandle, DeliveryHandle, SessionTask)
    where
        E: DialogEngine,
    {
        let (event_sender, event_receiver) = mpsc::channel(ACTOR_QUEUE_CAPACITY);
        let (delivery_request_sender, delivery_request_receiver) =
            mpsc::channel(DELIVERY_REQUEST_QUEUE_CAPACITY);

        let actor = ActorState {
            session_id,
            dialog_engine: Arc::new(dialog_engine),
            events: event_receiver,
            delivery_requests: delivery_request_receiver,
            event_channel_open: true,
            delivery_channel_open: true,
            history: DeliveredHistory::default(),
            current_request: None,
            current_user_text: None,
            current_model_task: None,
            ready_delivery: None,
            waiting_delivery: None,
            pending_deliveries: HashMap::new(),
            main_round: 0,
            request_id: 0,
            input_revision: 0,
            generation: 0,
            model_tasks: JoinSet::new(),
            task_counts: TaskCounts::default(),
        };

        let task = tokio::spawn(actor.run());
        (
            SessionHandle {
                events: event_sender,
            },
            DeliveryHandle::new(delivery_request_sender),
            SessionTask { task },
        )
    }
}

#[derive(Clone)]
pub struct SessionHandle {
    events: mpsc::Sender<ActorMessage>,
}

impl SessionHandle {
    pub async fn submit_text(
        &self,
        text: impl Into<String>,
    ) -> Result<DialogIdentity, SessionError> {
        let (reply, response) = oneshot::channel();
        self.events
            .send(ActorMessage::SubmitText {
                text: text.into(),
                reply,
            })
            .await
            .map_err(|_| SessionError::Closed)?;

        response.await.map_err(|_| SessionError::Closed)?
    }

    pub async fn history(&self) -> Result<HistorySnapshot, SessionError> {
        let (reply, response) = oneshot::channel();
        self.events
            .send(ActorMessage::ReadHistory { reply })
            .await
            .map_err(|_| SessionError::Closed)?;

        response.await.map_err(|_| SessionError::Closed)
    }

    pub async fn shutdown(&self) -> Result<(), SessionError> {
        let (reply, response) = oneshot::channel();
        self.events
            .send(ActorMessage::Shutdown { reply })
            .await
            .map_err(|_| SessionError::Closed)?;

        response.await.map_err(|_| SessionError::Closed)
    }
}

pub struct SessionTask {
    task: JoinHandle<SessionSummary>,
}

impl SessionTask {
    pub async fn wait(self) -> Result<SessionSummary, SessionTaskError> {
        self.task.await.map_err(SessionTaskError::from)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionSummary {
    history: HistorySnapshot,
    model_tasks_started: usize,
    model_tasks_completed: usize,
    model_tasks_aborted: usize,
    model_tasks_failed: usize,
}

impl SessionSummary {
    pub const fn history(&self) -> &HistorySnapshot {
        &self.history
    }

    pub const fn model_tasks_started(&self) -> usize {
        self.model_tasks_started
    }

    pub const fn model_tasks_completed(&self) -> usize {
        self.model_tasks_completed
    }

    pub const fn model_tasks_aborted(&self) -> usize {
        self.model_tasks_aborted
    }

    pub const fn model_tasks_failed(&self) -> usize {
        self.model_tasks_failed
    }
}

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum SessionError {
    #[error("session actor is closed")]
    Closed,
    #[error("session delivery boundary is closed")]
    DeliveryClosed,
    #[error("user text must not be empty")]
    EmptyInput,
    #[error("session model task limit reached")]
    ModelCapacityReached,
    #[error("session pending delivery capacity of 32 reached")]
    PendingDeliveryCapacityReached,
    #[error("session identity space exhausted")]
    IdentityExhausted,
}

#[derive(Debug, Error)]
pub enum SessionTaskError {
    #[error("session actor task failed: {0}")]
    Join(#[from] JoinError),
}

enum ActorMessage {
    SubmitText {
        text: String,
        reply: oneshot::Sender<Result<DialogIdentity, SessionError>>,
    },
    ReadHistory {
        reply: oneshot::Sender<HistorySnapshot>,
    },
    Shutdown {
        reply: oneshot::Sender<()>,
    },
}

struct DialogCompleted {
    identity: DialogIdentity,
    result: Result<DialogOutput, DialogError>,
}

#[derive(Default)]
struct TaskCounts {
    started: usize,
    completed: usize,
    aborted: usize,
    failed: usize,
}

struct ActorState {
    session_id: SessionId,
    dialog_engine: Arc<dyn DialogEngine>,
    events: mpsc::Receiver<ActorMessage>,
    delivery_requests: mpsc::Receiver<DeliveryRequest>,
    event_channel_open: bool,
    delivery_channel_open: bool,
    history: DeliveredHistory,
    current_request: Option<DialogIdentity>,
    current_user_text: Option<Arc<str>>,
    current_model_task: Option<AbortHandle>,
    ready_delivery: Option<Result<DeliveryCandidate, DeliveryError>>,
    waiting_delivery: Option<oneshot::Sender<Result<DeliveryCandidate, DeliveryError>>>,
    pending_deliveries: HashMap<DeliveryIdentity, DeliveryCandidate>,
    main_round: u32,
    request_id: u64,
    input_revision: u32,
    generation: u64,
    model_tasks: JoinSet<DialogCompleted>,
    task_counts: TaskCounts,
}

impl ActorState {
    async fn run(mut self) -> SessionSummary {
        let mut shutdown_reply = None;

        loop {
            if !self.event_channel_open && !self.delivery_channel_open {
                break;
            }

            tokio::select! {
                message = self.events.recv(), if self.event_channel_open => {
                    match message {
                        Some(ActorMessage::SubmitText { text, reply }) => {
                            let _ = reply.send(self.start_dialog(text));
                        }
                        Some(ActorMessage::ReadHistory { reply }) => {
                            let _ = reply.send(self.history.snapshot());
                        }
                        Some(ActorMessage::Shutdown { reply }) => {
                            shutdown_reply = Some(reply);
                            break;
                        }
                        None => self.event_channel_open = false,
                    }
                }
                request = self.delivery_requests.recv(), if self.delivery_channel_open => {
                    match request {
                        Some(request) => self.handle_delivery_request(request),
                        None => self.close_delivery_boundary(),
                    }
                }
                joined = self.model_tasks.join_next(), if !self.model_tasks.is_empty() => {
                    if let Some(result) = joined {
                        self.record_model_task_result(result);
                    }
                }
            }
        }

        self.model_tasks.abort_all();
        while let Some(result) = self.model_tasks.join_next().await {
            self.record_model_task_result(result);
        }

        let summary = SessionSummary {
            history: self.history.snapshot(),
            model_tasks_started: self.task_counts.started,
            model_tasks_completed: self.task_counts.completed,
            model_tasks_aborted: self.task_counts.aborted,
            model_tasks_failed: self.task_counts.failed,
        };

        if let Some(reply) = shutdown_reply {
            let _ = reply.send(());
        }

        summary
    }

    fn start_dialog(&mut self, text: String) -> Result<DialogIdentity, SessionError> {
        while let Some(result) = self.model_tasks.try_join_next() {
            self.record_model_task_result(result);
        }

        if self.delivery_requests.is_closed() || !self.delivery_channel_open {
            return Err(SessionError::DeliveryClosed);
        }
        if text.trim().is_empty() {
            return Err(SessionError::EmptyInput);
        }
        if self.pending_deliveries.len() >= MAX_PENDING_DELIVERIES {
            return Err(SessionError::PendingDeliveryCapacityReached);
        }
        if self.model_tasks.len() >= MAX_MODEL_TASKS {
            return Err(SessionError::ModelCapacityReached);
        }

        let main_round = self
            .main_round
            .checked_add(1)
            .ok_or(SessionError::IdentityExhausted)?;
        let request_id = self
            .request_id
            .checked_add(1)
            .ok_or(SessionError::IdentityExhausted)?;
        let input_revision = self
            .input_revision
            .checked_add(1)
            .ok_or(SessionError::IdentityExhausted)?;
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(SessionError::IdentityExhausted)?;

        self.main_round = main_round;
        self.request_id = request_id;
        self.input_revision = input_revision;
        self.generation = generation;

        let identity = DialogIdentity::new(
            self.session_id,
            MainRound::new(main_round),
            RequestId::new(request_id),
            InputRevision::new(input_revision),
            Generation::new(generation),
        );
        let user_text = Arc::<str>::from(text);
        let request = DialogRequest::new(
            identity,
            DialogSnapshot::new(self.history.snapshot(), Arc::clone(&user_text)),
        );

        if let Some(task) = self.current_model_task.take() {
            task.abort();
        }
        self.current_request = Some(identity);
        self.current_user_text = Some(Arc::clone(&user_text));
        self.ready_delivery = None;

        let dialog_engine = Arc::clone(&self.dialog_engine);
        let task = self.model_tasks.spawn(async move {
            let result = dialog_engine.generate(request).await;
            DialogCompleted { identity, result }
        });
        self.current_model_task = Some(task);
        self.task_counts.started += 1;

        Ok(identity)
    }

    fn close_delivery_boundary(&mut self) {
        self.delivery_channel_open = false;
        if let Some(task) = self.current_model_task.take() {
            task.abort();
        }
        self.current_request = None;
        self.current_user_text = None;
        self.ready_delivery = None;
        if let Some(reply) = self.waiting_delivery.take() {
            let _ = reply.send(Err(DeliveryError::Closed));
        }
        self.pending_deliveries.clear();
    }

    fn accept_dialog_completion(&mut self, completion: DialogCompleted) {
        if self.current_request != Some(completion.identity) {
            return;
        }

        self.current_model_task = None;
        let result = match completion.result {
            Ok(output) => {
                let delivery_identity = DeliveryIdentity::from(completion.identity);
                let Some(user_text) = self.current_user_text.as_ref().map(Arc::clone) else {
                    return;
                };
                Ok(DeliveryCandidate::new(
                    delivery_identity,
                    user_text,
                    output.into_text(),
                ))
            }
            Err(source) => Err(DeliveryError::DialogFailed {
                identity: completion.identity,
                source,
            }),
        };

        self.publish_delivery_result(result);
    }

    fn handle_delivery_request(&mut self, request: DeliveryRequest) {
        match request {
            DeliveryRequest::NextCandidate { reply } => {
                if let Some(result) = self.ready_delivery.take() {
                    self.dispatch_delivery_result(reply, result);
                    return;
                }

                if self
                    .waiting_delivery
                    .as_ref()
                    .is_some_and(oneshot::Sender::is_closed)
                {
                    self.waiting_delivery = None;
                }

                if self.waiting_delivery.is_none() {
                    self.waiting_delivery = Some(reply);
                } else {
                    let _ = reply.send(Err(DeliveryError::Closed));
                }
            }
            DeliveryRequest::Confirm { identity, reply } => {
                let result = self.confirm_delivery(identity);
                let _ = reply.send(result);
            }
        }
    }

    fn publish_delivery_result(&mut self, result: Result<DeliveryCandidate, DeliveryError>) {
        if let Some(reply) = self.waiting_delivery.take() {
            self.dispatch_delivery_result(reply, result);
        } else {
            self.ready_delivery = Some(result);
        }
    }

    fn dispatch_delivery_result(
        &mut self,
        reply: oneshot::Sender<Result<DeliveryCandidate, DeliveryError>>,
        result: Result<DeliveryCandidate, DeliveryError>,
    ) {
        let dispatched_candidate = result.as_ref().ok().cloned();
        match reply.send(result) {
            Ok(()) => {
                if let Some(candidate) = dispatched_candidate {
                    self.pending_deliveries
                        .insert(candidate.identity(), candidate);
                }
            }
            Err(result) => {
                self.ready_delivery = Some(result);
            }
        }
    }

    fn confirm_delivery(&mut self, identity: DeliveryIdentity) -> DeliveryConfirmation {
        if self.history.contains(identity) {
            self.pending_deliveries.remove(&identity);
            DeliveryConfirmation::AlreadyCommitted
        } else if self.history.has_round(identity.main_round()) {
            self.pending_deliveries.remove(&identity);
            DeliveryConfirmation::Rejected
        } else if let Some(candidate) = self.pending_deliveries.remove(&identity) {
            self.history.commit(DeliveredExchange::new(
                identity,
                candidate.user_text_arc(),
                candidate.assistant_text_arc(),
            ));
            DeliveryConfirmation::Committed
        } else {
            DeliveryConfirmation::Rejected
        }
    }

    fn record_model_task_result(&mut self, result: Result<DialogCompleted, JoinError>) {
        match result {
            Ok(completion) => {
                self.task_counts.completed += 1;
                self.accept_dialog_completion(completion);
            }
            Err(error) if error.is_cancelled() => {
                self.task_counts.aborted += 1;
            }
            Err(error) => {
                self.task_counts.failed += 1;
                let failed_current_task = self
                    .current_model_task
                    .as_ref()
                    .is_some_and(|task| task.id() == error.id());
                if failed_current_task {
                    self.current_model_task = None;
                    if let Some(identity) = self.current_request {
                        self.publish_delivery_result(Err(DeliveryError::DialogTaskFailed {
                            identity,
                            message: Arc::from(error.to_string()),
                        }));
                    }
                }
            }
        }
    }
}
