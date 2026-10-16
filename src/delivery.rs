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
