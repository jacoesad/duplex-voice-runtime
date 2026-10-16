use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use thiserror::Error;

use crate::domain::DialogIdentity;
use crate::history::HistorySnapshot;

pub type DialogFuture =
    Pin<Box<dyn Future<Output = Result<DialogOutput, DialogError>> + Send + 'static>>;

pub trait DialogEngine: Send + Sync + 'static {
    fn generate(&self, request: DialogRequest) -> DialogFuture;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogRequest {
    identity: DialogIdentity,
    snapshot: DialogSnapshot,
}

impl DialogRequest {
    pub(crate) fn new(identity: DialogIdentity, snapshot: DialogSnapshot) -> Self {
        Self { identity, snapshot }
    }

    pub const fn identity(&self) -> DialogIdentity {
        self.identity
    }

    pub const fn snapshot(&self) -> &DialogSnapshot {
        &self.snapshot
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogSnapshot {
    history: HistorySnapshot,
    user_text: Arc<str>,
}

impl DialogSnapshot {
    pub(crate) fn new(history: HistorySnapshot, user_text: Arc<str>) -> Self {
        Self { history, user_text }
    }

    pub const fn history(&self) -> &HistorySnapshot {
        &self.history
    }

    pub fn user_text(&self) -> &str {
        &self.user_text
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogOutput {
    assistant_text: Arc<str>,
}

impl DialogOutput {
    pub fn text(assistant_text: impl Into<Arc<str>>) -> Self {
        Self {
            assistant_text: assistant_text.into(),
        }
    }

    pub fn assistant_text(&self) -> &str {
        &self.assistant_text
    }

    pub(crate) fn into_text(self) -> Arc<str> {
        self.assistant_text
    }
}

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum DialogError {
    #[error("dialog generation failed: {0}")]
    GenerationFailed(Arc<str>),
}

impl DialogError {
    pub fn generation_failed(message: impl Into<Arc<str>>) -> Self {
        Self::GenerationFailed(message.into())
    }
}

#[derive(Clone, Debug)]
pub struct DeterministicDialogEngine {
    prefix: Arc<str>,
}

impl DeterministicDialogEngine {
    pub fn new(prefix: impl Into<Arc<str>>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

impl Default for DeterministicDialogEngine {
    fn default() -> Self {
        Self::new("Echo: ")
    }
}

impl DialogEngine for DeterministicDialogEngine {
    fn generate(&self, request: DialogRequest) -> DialogFuture {
        let prefix = Arc::clone(&self.prefix);
        let user_text = Arc::<str>::from(request.snapshot().user_text());

        Box::pin(async move { Ok(DialogOutput::text(format!("{prefix}{user_text}"))) })
    }
}
