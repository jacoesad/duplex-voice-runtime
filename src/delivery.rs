use std::sync::Arc;

use thiserror::Error;
use tokio::sync::{mpsc, oneshot};

use crate::dialog::DialogError;
use crate::domain::{DeliveryIdentity, DialogIdentity};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryCandidate {
    identity: DeliveryIdentity,
    user_text: Arc<str>,
    assistant_text: Arc<str>,
}

impl DeliveryCandidate {
    pub(crate) fn new(
        identity: DeliveryIdentity,
        user_text: Arc<str>,
        assistant_text: Arc<str>,
    ) -> Self {
        Self {
            identity,
            user_text,
            assistant_text,
        }
    }

    pub const fn identity(&self) -> DeliveryIdentity {
        self.identity
    }

    pub fn user_text(&self) -> &str {
        &self.user_text
    }

    pub fn assistant_text(&self) -> &str {
        &self.assistant_text
    }

    pub(crate) fn user_text_arc(&self) -> Arc<str> {
        Arc::clone(&self.user_text)
    }

    pub(crate) fn assistant_text_arc(&self) -> Arc<str> {
        Arc::clone(&self.assistant_text)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeliveryConfirmation {
    Committed,
    AlreadyCommitted,
    Rejected,
}

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum DeliveryError {
    #[error("session delivery boundary is closed")]
    Closed,
    #[error("dialog generation failed for {identity:?}: {source}")]
    DialogFailed {
        identity: DialogIdentity,
        #[source]
        source: DialogError,
    },
    #[error("dialog task failed for {identity:?}: {message}")]
    DialogTaskFailed {
        identity: DialogIdentity,
        message: Arc<str>,
    },
}

/// Receives and confirms delivery candidates.
///
/// Dropping the entire handle closes the delivery boundary.
pub struct DeliveryHandle {
    requests: mpsc::Sender<DeliveryRequest>,
    pending_candidate: Option<oneshot::Receiver<Result<DeliveryCandidate, DeliveryError>>>,
}

impl DeliveryHandle {
    pub(crate) fn new(requests: mpsc::Sender<DeliveryRequest>) -> Self {
        Self {
            requests,
            pending_candidate: None,
        }
    }

    /// Waits for a candidate without committing it to history.
    ///
    /// Canceling after enqueueing preserves the request and its result for the
    /// next call, without enqueueing another request. An already dispatched
    /// candidate remains receivable even after new input. Canceling before
    /// enqueueing leaves no pending request.
    pub async fn next_candidate(&mut self) -> Result<DeliveryCandidate, DeliveryError> {
        if self.pending_candidate.is_none() {
            let (reply, candidate) = oneshot::channel();
            self.requests
                .send(DeliveryRequest::NextCandidate { reply })
                .await
                .map_err(|_| DeliveryError::Closed)?;
            self.pending_candidate = Some(candidate);
        }

        let result = self
            .pending_candidate
            .as_mut()
            .expect("queued candidate request should have a receiver")
            .await;
        self.pending_candidate = None;

        result.map_err(|_| DeliveryError::Closed)?
    }

    pub async fn confirm(
        &self,
        identity: DeliveryIdentity,
    ) -> Result<DeliveryConfirmation, DeliveryError> {
        let (reply, confirmation) = oneshot::channel();
        self.requests
            .send(DeliveryRequest::Confirm { identity, reply })
            .await
            .map_err(|_| DeliveryError::Closed)?;

        confirmation.await.map_err(|_| DeliveryError::Closed)
    }
}

pub(crate) enum DeliveryRequest {
    NextCandidate {
        reply: oneshot::Sender<Result<DeliveryCandidate, DeliveryError>>,
    },
    Confirm {
        identity: DeliveryIdentity,
        reply: oneshot::Sender<DeliveryConfirmation>,
    },
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, Waker};

    use super::*;
    use crate::domain::{Generation, InputRevision, MainRound, RequestId, SessionId};

    fn poll_once<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
        let mut context = Context::from_waker(Waker::noop());
        future.poll(&mut context)
    }

    fn candidate(request_id: u64) -> DeliveryCandidate {
        DeliveryCandidate::new(
            DeliveryIdentity::new(
                SessionId::new(30),
                MainRound::new(2),
                RequestId::new(request_id),
                InputRevision::new(3),
            ),
            Arc::from(format!("input {request_id}")),
            Arc::from(format!("answer {request_id}")),
        )
    }

    fn take_candidate_reply(
        requests: &mut mpsc::Receiver<DeliveryRequest>,
    ) -> oneshot::Sender<Result<DeliveryCandidate, DeliveryError>> {
        let DeliveryRequest::NextCandidate { reply } = requests
            .try_recv()
            .expect("candidate request should be queued")
        else {
            panic!("queued request should ask for a candidate");
        };
        reply
    }

    fn assert_no_requests(requests: &mut mpsc::Receiver<DeliveryRequest>) {
        assert!(
            matches!(requests.try_recv(), Err(mpsc::error::TryRecvError::Empty)),
            "no additional delivery request should be queued"
        );
    }

    fn assert_fresh_candidate_request(
        delivery: &mut DeliveryHandle,
        requests: &mut mpsc::Receiver<DeliveryRequest>,
        expected: DeliveryCandidate,
    ) {
        let mut next = Box::pin(delivery.next_candidate());
        assert!(poll_once(next.as_mut()).is_pending());
        let reply = take_candidate_reply(requests);
        assert!(
            !reply.is_closed(),
            "fresh candidate receiver should be open"
        );
        reply
            .send(Ok(expected.clone()))
            .expect("fresh candidate should be accepted");
        assert_eq!(poll_once(next.as_mut()), Poll::Ready(Ok(expected)));
        assert_no_requests(requests);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cancellation_before_enqueue_allows_a_fresh_candidate_request() {
        let (request_sender, mut requests) = mpsc::channel(1);
        let expected = candidate(1);
        let (reply, _confirmation) = oneshot::channel();
        assert!(
            request_sender
                .try_send(DeliveryRequest::Confirm {
                    identity: expected.identity(),
                    reply,
                })
                .is_ok(),
            "confirmation should fill the request queue"
        );
        let mut delivery = DeliveryHandle::new(request_sender);
        let mut next = Box::pin(delivery.next_candidate());

        assert!(poll_once(next.as_mut()).is_pending());
        assert_eq!(requests.len(), 1);
        drop(next);

        assert!(matches!(
            requests.try_recv(),
            Ok(DeliveryRequest::Confirm { .. })
        ));
        assert_no_requests(&mut requests);
        assert_fresh_candidate_request(&mut delivery, &mut requests, expected);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cancellation_after_enqueue_resumes_the_original_request() {
        let (request_sender, mut requests) = mpsc::channel(1);
        let mut delivery = DeliveryHandle::new(request_sender);
        let expected = candidate(2);
        let mut next = Box::pin(delivery.next_candidate());

        assert!(poll_once(next.as_mut()).is_pending());
        let reply = take_candidate_reply(&mut requests);
        drop(next);
        assert!(
            !reply.is_closed(),
            "canceling the wait should preserve the original receiver"
        );

        let mut resumed = Box::pin(delivery.next_candidate());
        assert!(poll_once(resumed.as_mut()).is_pending());
        assert_no_requests(&mut requests);
        reply
            .send(Ok(expected.clone()))
            .expect("original candidate receiver should remain open");
        assert_eq!(poll_once(resumed.as_mut()), Poll::Ready(Ok(expected)));
        assert_no_requests(&mut requests);
        drop(resumed);

        assert_fresh_candidate_request(&mut delivery, &mut requests, candidate(3));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cancellation_after_reply_preserves_candidate_identity_and_text() {
        let (request_sender, mut requests) = mpsc::channel(1);
        let mut delivery = DeliveryHandle::new(request_sender);
        let expected = candidate(4);
        let mut next = Box::pin(delivery.next_candidate());

        assert!(poll_once(next.as_mut()).is_pending());
        let reply = take_candidate_reply(&mut requests);
        reply
            .send(Ok(expected.clone()))
            .expect("candidate should be sent before cancellation");
        // Drop the owning future after a successful send, without polling it again.
        drop(next);

        let mut resumed = Box::pin(delivery.next_candidate());
        assert_eq!(
            poll_once(resumed.as_mut()),
            Poll::Ready(Ok(expected.clone()))
        );
        assert_no_requests(&mut requests);
        drop(resumed);

        assert_fresh_candidate_request(&mut delivery, &mut requests, candidate(5));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dialog_error_after_cancellation_clears_the_candidate_request() {
        for reply_before_cancel in [false, true] {
            let (request_sender, mut requests) = mpsc::channel(1);
            let mut delivery = DeliveryHandle::new(request_sender);
            let expected = DeliveryError::DialogFailed {
                identity: DialogIdentity::new(
                    SessionId::new(30),
                    MainRound::new(2),
                    RequestId::new(6),
                    InputRevision::new(3),
                    Generation::new(4),
                ),
                source: DialogError::generation_failed("expected failure"),
            };
            let mut next = Box::pin(delivery.next_candidate());

            assert!(poll_once(next.as_mut()).is_pending());
            let reply = take_candidate_reply(&mut requests);
            if reply_before_cancel {
                reply
                    .send(Err(expected.clone()))
                    .expect("dialog error should be sent before cancellation");
                drop(next);
            } else {
                drop(next);
                reply
                    .send(Err(expected.clone()))
                    .expect("dialog error receiver should survive cancellation");
            }

            let mut resumed = Box::pin(delivery.next_candidate());
            assert_eq!(
                poll_once(resumed.as_mut()),
                Poll::Ready(Err(expected)),
                "typed error should survive cancellation: reply_before_cancel={reply_before_cancel}"
            );
            assert_no_requests(&mut requests);
            drop(resumed);

            assert_fresh_candidate_request(&mut delivery, &mut requests, candidate(7));
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reply_close_after_cancellation_clears_the_candidate_request() {
        for reply_closed_before_cancel in [false, true] {
            let (request_sender, mut requests) = mpsc::channel(1);
            let mut delivery = DeliveryHandle::new(request_sender);
            let mut next = Box::pin(delivery.next_candidate());

            assert!(poll_once(next.as_mut()).is_pending());
            let reply = take_candidate_reply(&mut requests);
            if reply_closed_before_cancel {
                drop(reply);
                drop(next);
            } else {
                drop(next);
                drop(reply);
            }

            let mut resumed = Box::pin(delivery.next_candidate());
            assert_eq!(
                poll_once(resumed.as_mut()),
                Poll::Ready(Err(DeliveryError::Closed)),
                "reply closure should survive cancellation: \
                 reply_closed_before_cancel={reply_closed_before_cancel}"
            );
            assert_no_requests(&mut requests);
            drop(resumed);

            assert_fresh_candidate_request(&mut delivery, &mut requests, candidate(8));
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn request_channel_close_after_cancellation_returns_closed() {
        let (request_sender, mut requests) = mpsc::channel(1);
        let mut delivery = DeliveryHandle::new(request_sender);
        let mut next = Box::pin(delivery.next_candidate());

        assert!(poll_once(next.as_mut()).is_pending());
        let reply = take_candidate_reply(&mut requests);
        drop(next);
        requests.close();
        drop(reply);

        for _ in 0..2 {
            let mut next = Box::pin(delivery.next_candidate());
            assert_eq!(
                poll_once(next.as_mut()),
                Poll::Ready(Err(DeliveryError::Closed))
            );
            assert!(matches!(
                requests.try_recv(),
                Err(mpsc::error::TryRecvError::Disconnected)
            ));
        }
    }
}
