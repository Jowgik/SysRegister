//! Is the usage ledger under one directory.

use crate::usage::source::Source;
use std::path::{Path, PathBuf};

/// The append-only usage ledger under one directory.
#[derive(Debug, Clone)]
pub struct Ledger {
    /// The directory that holds the segment files, one per source.
    pub(super) dir: PathBuf,
    awake: PathBuf,
    cpu: PathBuf,
    egress: PathBuf,
    ingress: PathBuf,
    request: PathBuf,
    transaction: PathBuf,
    head: PathBuf,
    answer: PathBuf,
    timeouts: PathBuf,
}

impl Ledger {
    /// The ledger whose segments are written under `dir`.
    #[must_use]
    pub fn at(dir: PathBuf) -> Self {
        let awake = dir.join("awake-ledger.seg");
        let cpu = dir.join("cgroup-cpu.seg");
        let egress = dir.join("net-egress.seg");
        let ingress = dir.join("net-ingress.seg");
        let request = dir.join("request-ledger.seg");
        let transaction = dir.join("transaction-ledger.seg");
        let head = dir.join("head-store.seg");
        let answer = dir.join("answer-ledger.seg");
        let timeouts = dir.join("gate-timeouts.seg");
        Self { dir, awake, cpu, egress, ingress, request, transaction, head, answer, timeouts }
    }

    /// The segment file of `source` under the ledger's directory.
    pub(super) fn segment(&self, source: &Source) -> &Path {
        match source {
            Source::AwakeLedger => &self.awake,
            Source::CgroupCpu => &self.cpu,
            Source::NetEgress => &self.egress,
            Source::NetIngress => &self.ingress,
            Source::RequestLedger => &self.request,
            Source::TransactionLedger => &self.transaction,
            Source::HeadStore => &self.head,
            Source::AnswerLedger => &self.answer,
            Source::GateTimeouts => &self.timeouts,
        }
    }
}
