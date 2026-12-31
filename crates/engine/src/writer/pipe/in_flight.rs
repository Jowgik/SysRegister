//! The batches of a wall in flight on its connections.

use super::done::Done;
use super::flight::Flight;
use super::job::Job;
use super::progress::Progress;
use crate::schema::References;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

/// The connections of a wall's writer and the batches in flight on them.
#[derive(Debug)]
pub struct Pipe {
    pub(super) asks: Vec<mpsc::Sender<Job>>,
    /// The writer tasks, one for each connection, whose end the decider hears while it waits (`wake`).
    pub(super) tasks: Vec<JoinHandle<()>>,
    /// The places of the connections that hold no batch.
    pub(super) free: BTreeSet<usize>,
    pub(super) done: mpsc::Receiver<Done>,
    /// The batches in flight, keyed by id, which rises with each batch sent: the first key is the first batch sent.
    pub(super) flight: BTreeMap<u64, Flight>,
    pub(super) order: Arc<watch::Sender<Progress>>,
    pub(super) next: u64,
    /// The id of the first batch of the run going on: a report of a batch below it is of a run already ended (`end_run`).
    pub(super) run: u64,
    pub(super) references: References,
}
