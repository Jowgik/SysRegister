//! A wall's writer as its callers hold it.

use super::message::Envelope;
use super::time::{Ticket, Time};
use crate::refusal::Refusal;
use base::id::Uuid;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use tokio::sync::{Mutex, mpsc, watch};
use tokio::task::JoinHandle;
use trigger::key::KeySet;

/// A wall's writer as its callers hold it: the way to send it a command, and its task.
#[derive(Debug, Clone)]
pub struct Writer {
    pub(super) wall: Uuid,
    pub(super) running: Arc<Running>,
    /// The wall's origin keys as the writer last published them: the keys a caller checks the signature of its command against, in its
    /// own task, before the command reaches the writer's one line (`Command::arrived`).
    pub(super) origin: watch::Receiver<Arc<KeySet>>,
    /// Where the time of the wall's batches is asked for before a command is sent.
    pub(super) time: Asking,
}

/// Where a caller asks for the time of the batch its command goes in: the database's reading task, or nowhere, for a wall that
/// replays a record (its times are the record's).
#[derive(Debug, Clone)]
pub enum Asking {
    /// The database's reading task (`Time::ask`).
    Database(Time),
    /// A replayed wall: nothing is asked.
    Replay,
}

impl Asking {
    /// The ask for the time a command makes before it is sent.
    ///
    /// # Errors
    /// As `Time::ask`.
    pub(super) fn ticket(&self) -> Result<Ticket, Refusal> {
        match self {
            Self::Database(time) => Ok(Ticket::Asked(time.ask()?)),
            Self::Replay => Ok(Ticket::Unasked),
        }
    }
}

/// A wall's writer task as its callers share it: the channel commands reach it by, and its end, held until the one `close`
/// that takes it.
#[derive(Debug)]
pub struct Running {
    pub(super) inbox: mpsc::Sender<Envelope>,
    pub(super) handle: Mutex<Option<JoinHandle<Result<u64, Refusal>>>>,
    /// The refusal the writer's task stopped on, set once by the task before its inbox closes (`Applying::run`).
    pub(super) stopped: Arc<OnceLock<Refusal>>,
    /// Set by the one `close` that takes the task's end, before the task is told to stop.
    pub(super) closed: AtomicBool,
}

impl Running {
    /// Why the writer takes no more: the refusal it stopped on, whole, when it stopped on its own; `WriterClosed` when its owner
    /// closed it; `WriterCrashed` when neither did, so its task was lost: it ends on its own only once every caller is gone.
    pub(super) fn gone(&self) -> Refusal {
        match self.stopped.get() {
            Some(cause) => Refusal::WriterStopped(Box::new(cause.clone())),
            None if self.closed.load(Ordering::SeqCst) => Refusal::WriterClosed,
            None => Refusal::WriterCrashed,
        }
    }
}

impl Writer {
    /// The wall this writer serves.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }
}
