//! The tasks a program begins for work that goes on when its caller is gone, held by one owner until each one's end is read.

use crate::error_stream::named;
use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;
use std::sync::{Mutex, PoisonError};
use tokio::sync::oneshot;
use tokio::sync::oneshot::error::TryRecvError;
use tokio::task::{Id, JoinSet};

/// A task ended without its outcome, or its owner can begin none: the channel its outcome comes on closed with nothing sent. The owner
/// names the cause on the error stream (`Tasks::read_back`).
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum TaskLost {
    /// The task ended without its outcome.
    Lost,
}

impl<T> From<PoisonError<T>> for TaskLost {
    fn from(_poisoned: PoisonError<T>) -> Self {
        Self::Lost
    }
}

/// The owner of the tasks begun through it. Each is named, and each end is read: a task lost, by a panic, is named on the error stream
/// when it is read back. Dropped, it ends every task still running.
#[derive(Debug)]
pub struct Tasks {
    whose: &'static str,
    running: Mutex<Running>,
}

/// The tasks not read back yet, and what each one does.
#[derive(Debug)]
pub struct Running {
    tasks: JoinSet<()>,
    names: HashMap<Id, String>,
}

impl Tasks {
    /// No task yet, of the owner named `whose` on the error stream.
    #[must_use]
    pub fn of(whose: &'static str) -> Self {
        Self { whose, running: Mutex::new(Running { tasks: JoinSet::new(), names: HashMap::new() }) }
    }

    /// `work`, named `what`, run as a task of its own.
    ///
    /// # Errors
    /// `TaskLost` when a thread panicked while it held the owner; `work` is not begun.
    pub fn hold(&self, what: String, work: impl Future<Output = ()> + Send + 'static) -> Result<(), TaskLost> {
        self.read_back()?;
        let mut running = self.running.lock()?;
        let id = running.tasks.spawn(work).id();
        let _none = running.names.insert(id, what);
        Ok(())
    }

    /// `work`, named `what`, run as a task of its own whose outcome its caller waits for (`Begun::ended`). A caller that goes away does not
    /// stop it: a refusal it then ends in is named on the error stream.
    ///
    /// # Errors
    /// As `hold`.
    pub fn begin<T, E>(&self, what: String, work: impl Future<Output = Result<T, E>> + Send + 'static) -> Result<Begun<T, E>, TaskLost>
    where
        T: Send + 'static,
        E: Debug + Send + 'static,
    {
        let (told, heard) = oneshot::channel();
        let (whose, doing) = (self.whose, what.clone());
        self.hold(what.clone(), async move {
            match told.send(work.await) {
                Ok(()) | Err(Ok(_)) => {}
                Err(Err(refused)) => {
                    let said = shown(&refused);
                    unheard(whose, &doing, &said);
                }
            }
        })?;
        Ok(Begun { whose, what, heard, show: shown })
    }

    /// Every task that has ended read back, and each one lost named with its cause.
    ///
    /// # Errors
    /// `TaskLost` when a thread panicked while it held the owner.
    pub fn read_back(&self) -> Result<(), TaskLost> {
        let mut running = self.running.lock()?;
        while let Some(ended) = running.tasks.try_join_next_with_id() {
            match ended {
                Ok((id, ())) => {
                    let _what = running.names.remove(&id);
                }
                Err(lost) => match running.names.remove(&lost.id()) {
                    Some(what) => named(format_args!("{}: the task of {what} was lost: {lost}", self.whose)),
                    None => named(format_args!("{}: a task was lost: {lost}", self.whose)),
                },
            }
        }
        Ok(())
    }
}

/// The outcome of a task its owner holds, waited for by its caller. Dropped unread, a refusal that had come is named on the error stream.
#[derive(Debug)]
pub struct Begun<T, E> {
    whose: &'static str,
    what: String,
    heard: oneshot::Receiver<Result<T, E>>,
    show: fn(&E) -> String,
}

impl<T, E> Begun<T, E> {
    /// The task's outcome, once it ends.
    ///
    /// # Errors
    /// `TaskLost` when the task ended without it.
    pub async fn ended(mut self) -> Result<Result<T, E>, TaskLost> {
        (&mut self.heard).await.map_err(|_closed| TaskLost::Lost)
    }
}

impl<T, E> Drop for Begun<T, E> {
    fn drop(&mut self) {
        self.heard.close();
        match self.heard.try_recv() {
            Ok(Err(refused)) => {
                let said = (self.show)(&refused);
                unheard(self.whose, &self.what, &said);
            }
            Ok(Ok(_)) | Err(TryRecvError::Empty | TryRecvError::Closed) => {}
        }
    }
}

/// A refusal as its `Debug` text, for the one stream line it is named on.
fn shown<E: Debug>(refused: &E) -> String {
    format!("{refused:?}")
}

/// A refusal whose caller was gone, named on the error stream.
fn unheard(whose: &str, what: &str, said: &str) {
    named(format_args!("{whose}: {what} was refused after its caller was gone: {said}"));
}
