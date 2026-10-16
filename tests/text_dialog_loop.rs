use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use duplex_voice_runtime::{
    DeliveryConfirmation, DeliveryError, DeliveryIdentity, DeterministicDialogEngine, DialogEngine,
    DialogError, DialogFuture, DialogOutput, DialogRequest, Generation, InputRevision, MainRound,
    RequestId, SessionActor, SessionError, SessionId,
};
use tokio::sync::{Notify, mpsc, oneshot};
use tokio::time::timeout;

#[tokio::test(flavor = "current_thread")]
async fn history_remains_unchanged_before_delivery_confirmation() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(10), DeterministicDialogEngine::default());

    session
        .submit_text("not delivered yet")
        .await
        .expect("input should be accepted");
    let candidate = delivery
        .next_candidate()
        .await
        .expect("fake delivery should receive a candidate");

    assert_eq!(candidate.assistant_text(), "Echo: not delivered yet");
    assert!(session.history().await.expect("history read").is_empty());

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert!(summary.history().is_empty());
}

#[tokio::test(flavor = "current_thread")]
async fn delivery_confirmation_commits_exchange_exactly_once() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(11), DeterministicDialogEngine::default());

    session
        .submit_text("commit once")
        .await
        .expect("input should be accepted");
    let candidate = delivery
        .next_candidate()
        .await
        .expect("fake delivery should receive a candidate");

    assert_eq!(
        delivery
            .confirm(candidate.identity())
            .await
            .expect("first confirmation"),
        DeliveryConfirmation::Committed
    );
    assert_eq!(
        delivery
            .confirm(candidate.identity())
            .await
            .expect("duplicate confirmation"),
        DeliveryConfirmation::AlreadyCommitted
    );

    let history = session.history().await.expect("history read");
    assert_eq!(history.len(), 1);
    assert_eq!(history.exchanges()[0].user_text(), "commit once");
    assert_eq!(history.exchanges()[0].assistant_text(), "Echo: commit once");

    session.shutdown().await.expect("shutdown should complete");
    task.wait().await.expect("actor should complete");
}

#[tokio::test(flavor = "current_thread")]
async fn delayed_older_generation_is_rejected_after_new_input() {
    let (request_sender, mut requests) = mpsc::channel(4);
    let engine = ControlledDialogEngine { request_sender };
    let (session, mut delivery, task) = SessionActor::spawn(SessionId::new(12), engine);

    let old_identity = session
        .submit_text("old input")
        .await
        .expect("old input should be accepted");
    let old_request = requests.recv().await.expect("old model request");
    assert_eq!(old_request.request.identity(), old_identity);

    let new_identity = session
        .submit_text("new input")
        .await
        .expect("new input should be accepted");
    let new_request = requests.recv().await.expect("new model request");
    assert_eq!(new_request.request.identity(), new_identity);

    new_request
        .response
        .send(DialogOutput::text("new answer"))
        .expect("new response receiver should be open");
    let candidate = delivery
        .next_candidate()
        .await
        .expect("new generation should produce a candidate");
    assert_eq!(candidate.identity(), DeliveryIdentity::from(new_identity));
    assert_eq!(candidate.assistant_text(), "new answer");

    assert!(
        old_request
            .response
            .send(DialogOutput::text("stale answer"))
            .is_err(),
        "superseded model task should be canceled"
    );
    assert!(
        timeout(Duration::from_millis(50), delivery.next_candidate())
            .await
            .is_err(),
        "stale output must not reach delivery"
    );
    assert!(session.history().await.expect("history read").is_empty());

    assert_eq!(
        delivery
            .confirm(candidate.identity())
            .await
            .expect("new confirmation"),
        DeliveryConfirmation::Committed
    );
    let history = session.history().await.expect("history read");
    assert_eq!(history.len(), 1);
    assert_eq!(history.exchanges()[0].assistant_text(), "new answer");

    session.shutdown().await.expect("shutdown should complete");
    task.wait().await.expect("actor should complete");
}

#[tokio::test(flavor = "current_thread")]
async fn repeated_replacement_does_not_exhaust_model_capacity() {
    let (request_sender, mut requests) = mpsc::channel(64);
    let engine = ControlledDialogEngine { request_sender };
    let (session, mut delivery, task) = SessionActor::spawn(SessionId::new(19), engine);
    let mut controlled_requests = Vec::new();

    for index in 0..32 {
        session
            .submit_text(format!("input {index}"))
            .await
            .expect("replacement input should be accepted");
        controlled_requests.push(requests.recv().await.expect("model request"));
        tokio::task::yield_now().await;
    }

    let latest = controlled_requests.pop().expect("latest request");
    for stale in controlled_requests {
        assert!(
            stale
                .response
                .send(DialogOutput::text("stale answer"))
                .is_err(),
            "every superseded model task should be canceled"
        );
    }

    latest
        .response
        .send(DialogOutput::text("latest answer"))
        .expect("latest model task should remain active");
    let candidate = delivery
        .next_candidate()
        .await
        .expect("latest generation should produce a candidate");
    assert_eq!(candidate.assistant_text(), "latest answer");

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_started(), 32);
    assert_eq!(summary.model_tasks_aborted(), 31);
}

#[tokio::test(flavor = "current_thread")]
async fn shutdown_waits_for_deliberately_pending_model_task() {
    let started = Arc::new(Notify::new());
    let dropped = Arc::new(AtomicBool::new(false));
    let engine = PendingDialogEngine {
        started: Arc::clone(&started),
        dropped: Arc::clone(&dropped),
    };
    let (session, _delivery, task) = SessionActor::spawn(SessionId::new(13), engine);

    session
        .submit_text("remain pending")
        .await
        .expect("input should be accepted");
    timeout(Duration::from_secs(1), started.notified())
        .await
        .expect("pending model future should be polled");

    session.shutdown().await.expect("shutdown should complete");
    assert!(
        dropped.load(Ordering::SeqCst),
        "shutdown must wait for the pending model future to be dropped"
    );
    let summary = task.wait().await.expect("actor should complete");

    assert!(dropped.load(Ordering::SeqCst));
    assert_eq!(summary.model_tasks_started(), 1);
    assert_eq!(summary.model_tasks_completed(), 0);
    assert_eq!(summary.model_tasks_aborted(), 1);
    assert_eq!(summary.model_tasks_failed(), 0);
}

#[tokio::test(flavor = "current_thread")]
async fn deterministic_fake_flow_requires_no_external_provider() {
    let (session, mut delivery, task) = SessionActor::spawn(
        SessionId::new(14),
        DeterministicDialogEngine::new("Assistant: "),
    );

    let identity = session
        .submit_text("hello")
        .await
        .expect("input should be accepted");
    assert_eq!(identity.main_round(), MainRound::new(1));
    assert_eq!(identity.request_id(), RequestId::new(1));
    assert_eq!(identity.input_revision(), InputRevision::new(1));
    assert_eq!(identity.generation(), Generation::new(1));

    let candidate = delivery
        .next_candidate()
        .await
        .expect("fake delivery should receive a candidate");
    assert_eq!(candidate.user_text(), "hello");
    assert_eq!(candidate.assistant_text(), "Assistant: hello");
    assert_eq!(
        delivery
            .confirm(candidate.identity())
            .await
            .expect("confirmation"),
        DeliveryConfirmation::Committed
    );

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.history().len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn late_confirmation_settles_an_already_dispatched_round() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(15), DeterministicDialogEngine::default());

    session
        .submit_text("first")
        .await
        .expect("first input should be accepted");
    let first = delivery
        .next_candidate()
        .await
        .expect("first candidate should dispatch");

    session
        .submit_text("second")
        .await
        .expect("second input should be accepted");
    let second = delivery
        .next_candidate()
        .await
        .expect("second candidate should dispatch");

    assert_eq!(
        delivery
            .confirm(first.identity())
            .await
            .expect("late confirmation"),
        DeliveryConfirmation::Committed
    );
    assert_eq!(
        delivery
            .confirm(second.identity())
            .await
            .expect("current confirmation"),
        DeliveryConfirmation::Committed
    );

    let history = session.history().await.expect("history read");
    assert_eq!(history.len(), 2);
    assert_eq!(history.exchanges()[0].assistant_text(), "Echo: first");
    assert_eq!(history.exchanges()[1].assistant_text(), "Echo: second");

    session.shutdown().await.expect("shutdown should complete");
    task.wait().await.expect("actor should complete");
}

#[tokio::test(flavor = "current_thread")]
async fn dialog_error_reaches_the_delivery_boundary() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(16), FailingDialogEngine);
    let identity = session
        .submit_text("fail")
        .await
        .expect("input should be accepted");

    assert!(matches!(
        delivery.next_candidate().await,
        Err(DeliveryError::DialogFailed {
            identity: failed_identity,
            ..
        }) if failed_identity == identity
    ));

    session.shutdown().await.expect("shutdown should complete");
    task.wait().await.expect("actor should complete");
}

#[tokio::test(flavor = "current_thread")]
async fn panicking_dialog_task_reaches_the_delivery_boundary() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(17), PanickingDialogEngine);
    let identity = session
        .submit_text("panic")
        .await
        .expect("input should be accepted");

    assert!(matches!(
        delivery.next_candidate().await,
        Err(DeliveryError::DialogTaskFailed {
            identity: failed_identity,
            ..
        }) if failed_identity == identity
    ));

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_failed(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn dropping_all_handles_stops_a_pending_model_task() {
    let started = Arc::new(Notify::new());
    let dropped = Arc::new(AtomicBool::new(false));
    let engine = PendingDialogEngine {
        started: Arc::clone(&started),
        dropped: Arc::clone(&dropped),
    };
    let (session, delivery, task) = SessionActor::spawn(SessionId::new(18), engine);

    session
        .submit_text("drop handles")
        .await
        .expect("input should be accepted");
    started.notified().await;
    drop(session);
    drop(delivery);

    let summary = timeout(Duration::from_secs(1), task.wait())
        .await
        .expect("actor should not be kept alive by its model task")
        .expect("actor should complete");
    assert!(dropped.load(Ordering::SeqCst));
    assert_eq!(summary.model_tasks_aborted(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn dropping_session_handle_preserves_delivery_settlement() {
    let (request_sender, mut requests) = mpsc::channel(1);
    let engine = ControlledDialogEngine { request_sender };
    let (session, mut delivery, task) = SessionActor::spawn(SessionId::new(20), engine);

    session
        .submit_text("settle after session close")
        .await
        .expect("input should be accepted");
    let request = requests.recv().await.expect("model request");
    drop(session);

    request
        .response
        .send(DialogOutput::text("settled answer"))
        .expect("model task should remain active");
    let candidate = delivery
        .next_candidate()
        .await
        .expect("delivery should remain open");
    assert_eq!(
        delivery
            .confirm(candidate.identity())
            .await
            .expect("confirmation should remain available"),
        DeliveryConfirmation::Committed
    );
    drop(delivery);

    let summary = timeout(Duration::from_secs(1), task.wait())
        .await
        .expect("actor should stop after delivery closes")
        .expect("actor should complete");
    assert_eq!(summary.history().len(), 1);
    assert_eq!(
        summary.history().exchanges()[0].assistant_text(),
        "settled answer"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn dropping_delivery_handle_closes_submission_and_stops_model_work() {
    let (session, delivery, task) =
        SessionActor::spawn(SessionId::new(21), DeterministicDialogEngine::default());
    drop(delivery);

    assert_eq!(
        session.submit_text("must not start").await,
        Err(SessionError::DeliveryClosed)
    );
    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_started(), 0);

    let started = Arc::new(Notify::new());
    let dropped = Arc::new(AtomicBool::new(false));
    let engine = PendingDialogEngine {
        started: Arc::clone(&started),
        dropped: Arc::clone(&dropped),
    };
    let (session, delivery, task) = SessionActor::spawn(SessionId::new(22), engine);

    session
        .submit_text("abort after delivery closes")
        .await
        .expect("input should be accepted");
    started.notified().await;
    drop(delivery);

    timeout(Duration::from_secs(1), async {
        while !dropped.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("pending model task should be released");
    assert_eq!(
        session.submit_text("delivery is closed").await,
        Err(SessionError::DeliveryClosed)
    );

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_started(), 1);
    assert_eq!(summary.model_tasks_aborted(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn pending_delivery_capacity_is_bounded_and_released_by_confirmation() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(23), DeterministicDialogEngine::default());
    let mut identities = Vec::new();

    for index in 0..32 {
        session
            .submit_text(format!("pending {index}"))
            .await
            .expect("input within capacity should be accepted");
        identities.push(
            delivery
                .next_candidate()
                .await
                .expect("candidate should be dispatched")
                .identity(),
        );
    }

    assert_eq!(
        session.submit_text("over capacity").await,
        Err(SessionError::PendingDeliveryCapacityReached)
    );
    assert_eq!(
        delivery
            .confirm(identities[0])
            .await
            .expect("confirmation should succeed"),
        DeliveryConfirmation::Committed
    );

    let resumed_identity = session
        .submit_text("capacity restored")
        .await
        .expect("confirmation should release capacity");
    let resumed_candidate = delivery
        .next_candidate()
        .await
        .expect("candidate should dispatch after capacity is released");
    assert_eq!(
        resumed_candidate.identity(),
        DeliveryIdentity::from(resumed_identity)
    );

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_started(), 33);
}

#[tokio::test(flavor = "current_thread")]
async fn canceled_delivery_retries_preserve_candidates_and_release_capacity() {
    struct CandidateWake(AtomicBool);

    impl Wake for CandidateWake {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    let (request_sender, mut requests) = mpsc::channel(1);
    let engine = ControlledDialogEngine { request_sender };
    let (session, mut delivery, task) = SessionActor::spawn(SessionId::new(25), engine);
    let mut identities = Vec::new();
    let mut candidates = Vec::new();

    for index in 0..32 {
        let identity = session
            .submit_text(format!("pending {index}"))
            .await
            .expect("input within capacity should be accepted");
        let request = requests.recv().await.expect("controlled model request");
        assert_eq!(request.request.identity(), identity);

        if let Some(previous_identity) = identities.last() {
            let recovered = timeout(Duration::from_secs(1), delivery.next_candidate())
                .await
                .expect("retry should not wait for the new model response")
                .expect("canceled candidate should survive new input");
            assert_eq!(recovered.identity(), *previous_identity);
            assert_eq!(recovered.user_text(), format!("pending {}", index - 1));
            assert_eq!(recovered.assistant_text(), format!("answer {}", index - 1));
            candidates.push(recovered);
        }

        let wake = Arc::new(CandidateWake(AtomicBool::new(false)));
        let waker = Waker::from(Arc::clone(&wake));
        let mut next = Box::pin(delivery.next_candidate());
        assert!(
            next.as_mut()
                .poll(&mut Context::from_waker(&waker))
                .is_pending()
        );
        assert!(!wake.0.load(Ordering::SeqCst));
        request
            .response
            .send(DialogOutput::text(format!("answer {index}")))
            .expect("controlled model response should be accepted");

        // Observe the Actor's reply wake without polling the receiver again.
        timeout(Duration::from_secs(1), async {
            while !wake.0.load(Ordering::SeqCst) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("Actor should dispatch the candidate before cancellation");
        drop(next);
        identities.push(DeliveryIdentity::from(identity));
    }

    assert!(session.history().await.expect("history read").is_empty());
    assert_eq!(
        session.submit_text("over capacity").await,
        Err(SessionError::PendingDeliveryCapacityReached)
    );
    let last = timeout(Duration::from_secs(1), delivery.next_candidate())
        .await
        .expect("last canceled candidate should be immediately recoverable")
        .expect("last candidate should survive cancellation");
    assert_eq!(last.identity(), identities[31]);
    assert_eq!(last.user_text(), "pending 31");
    assert_eq!(last.assistant_text(), "answer 31");
    candidates.push(last);
    assert!(session.history().await.expect("history read").is_empty());

    assert_eq!(
        delivery.confirm(identities[0]).await.expect("confirmation"),
        DeliveryConfirmation::Committed
    );
    assert_eq!(
        delivery
            .confirm(identities[0])
            .await
            .expect("duplicate confirmation"),
        DeliveryConfirmation::AlreadyCommitted
    );
    assert_eq!(session.history().await.expect("history read").len(), 1);

    let restored_identity = session
        .submit_text("capacity restored")
        .await
        .expect("confirmation should release capacity");
    let request = requests.recv().await.expect("restored model request");
    assert_eq!(request.request.identity(), restored_identity);
    request
        .response
        .send(DialogOutput::text("restored answer"))
        .expect("restored model response should be accepted");
    let restored = delivery
        .next_candidate()
        .await
        .expect("restored candidate should dispatch");
    assert_eq!(
        restored.identity(),
        DeliveryIdentity::from(restored_identity)
    );
    assert_eq!(restored.user_text(), "capacity restored");
    assert_eq!(restored.assistant_text(), "restored answer");
    candidates.push(restored);
    assert_eq!(
        session.submit_text("full again").await,
        Err(SessionError::PendingDeliveryCapacityReached)
    );

    for candidate in &candidates[1..] {
        assert_eq!(
            delivery
                .confirm(candidate.identity())
                .await
                .expect("recovered candidate confirmation"),
            DeliveryConfirmation::Committed
        );
        assert_eq!(
            delivery
                .confirm(candidate.identity())
                .await
                .expect("duplicate recovered candidate confirmation"),
            DeliveryConfirmation::AlreadyCommitted
        );
    }

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(summary.model_tasks_started(), 33);
    assert_eq!(summary.model_tasks_completed(), 33);
    assert_eq!(summary.model_tasks_aborted(), 0);
    assert_eq!(summary.model_tasks_failed(), 0);
    assert_eq!(summary.history().len(), candidates.len());
    for (exchange, candidate) in summary.history().exchanges().iter().zip(&candidates) {
        assert_eq!(exchange.delivery_identity(), candidate.identity());
        assert_eq!(exchange.user_text(), candidate.user_text());
        assert_eq!(exchange.assistant_text(), candidate.assistant_text());
    }
}

#[tokio::test(flavor = "current_thread")]
async fn reverse_confirmation_preserves_main_round_history_order() {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(24), DeterministicDialogEngine::default());

    session
        .submit_text("round one")
        .await
        .expect("first input should be accepted");
    let first = delivery
        .next_candidate()
        .await
        .expect("first candidate should dispatch");
    session
        .submit_text("round two")
        .await
        .expect("second input should be accepted");
    let second = delivery
        .next_candidate()
        .await
        .expect("second candidate should dispatch");

    assert_eq!(
        delivery
            .confirm(second.identity())
            .await
            .expect("second confirmation"),
        DeliveryConfirmation::Committed
    );
    assert_eq!(
        delivery
            .confirm(first.identity())
            .await
            .expect("first confirmation"),
        DeliveryConfirmation::Committed
    );

    let history = session.history().await.expect("history read");
    assert_eq!(
        history
            .exchanges()
            .iter()
            .map(|exchange| exchange.delivery_identity().main_round())
            .collect::<Vec<_>>(),
        vec![MainRound::new(1), MainRound::new(2)]
    );

    session.shutdown().await.expect("shutdown should complete");
    let summary = task.wait().await.expect("actor should complete");
    assert_eq!(
        summary
            .history()
            .exchanges()
            .iter()
            .map(|exchange| exchange.delivery_identity().main_round())
            .collect::<Vec<_>>(),
        vec![MainRound::new(1), MainRound::new(2)]
    );
}

struct ControlledDialogEngine {
    request_sender: mpsc::Sender<ControlledRequest>,
}

impl DialogEngine for ControlledDialogEngine {
    fn generate(&self, request: DialogRequest) -> DialogFuture {
        let request_sender = self.request_sender.clone();

        Box::pin(async move {
            let (response, receiver) = oneshot::channel();
            request_sender
                .send(ControlledRequest { request, response })
                .await
                .map_err(|_| DialogError::generation_failed("request control closed"))?;
            receiver
                .await
                .map_err(|_| DialogError::generation_failed("response control closed"))
        })
    }
}

struct ControlledRequest {
    request: DialogRequest,
    response: oneshot::Sender<DialogOutput>,
}

struct FailingDialogEngine;

impl DialogEngine for FailingDialogEngine {
    fn generate(&self, _request: DialogRequest) -> DialogFuture {
        Box::pin(async { Err(DialogError::generation_failed("expected failure")) })
    }
}

struct PanickingDialogEngine;

impl DialogEngine for PanickingDialogEngine {
    fn generate(&self, _request: DialogRequest) -> DialogFuture {
        Box::pin(async { panic!("expected panic") })
    }
}

struct PendingDialogEngine {
    started: Arc<Notify>,
    dropped: Arc<AtomicBool>,
}

impl DialogEngine for PendingDialogEngine {
    fn generate(&self, _request: DialogRequest) -> DialogFuture {
        Box::pin(PendingDialogFuture {
            started: Arc::clone(&self.started),
            dropped: Arc::clone(&self.dropped),
            notified: false,
        })
    }
}

struct PendingDialogFuture {
    started: Arc<Notify>,
    dropped: Arc<AtomicBool>,
    notified: bool,
}

impl Future for PendingDialogFuture {
    type Output = Result<DialogOutput, DialogError>;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<Self::Output> {
        if !self.notified {
            self.started.notify_one();
            self.notified = true;
        }
        Poll::Pending
    }
}

impl Drop for PendingDialogFuture {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}
