//! Is one usage event.

use crate::usage::source::Source;
use serde::{Deserialize, Serialize};

/// One append-only usage event, each belonging to one `Source`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entry {
    /// The product woke.
    Wake,
    /// The product paused.
    Pause,
    /// CPU seconds used.
    CpuSeconds(u64),
    /// Bytes sent out.
    EgressBytes(u64),
    /// Reads served.
    Reads(u64),
    /// Acts applied.
    Acts(u64),
    /// Writes made.
    Writes(u64),
    /// Bytes of one head object's body the sealer uploaded to the head store.
    HeadStoreBytes(u64),
    /// Bytes received from the clients of one gate connection.
    IngressBytes(u64),
    /// One request answered to a proven key within its limit, with the HTTP status of its answer.
    Answered(u16),
    /// Connections the host's gate ended at a deadline: a request not read whole in time, or a product that did not wake in time.
    GateTimeouts(u64),
}

/// The source an entry belongs to.
pub(super) fn source_of(entry: &Entry) -> Source {
    match entry {
        Entry::Wake | Entry::Pause => Source::AwakeLedger,
        Entry::CpuSeconds(_value) => Source::CgroupCpu,
        Entry::EgressBytes(_value) => Source::NetEgress,
        Entry::IngressBytes(_value) => Source::NetIngress,
        Entry::Reads(_value) | Entry::Acts(_value) => Source::RequestLedger,
        Entry::Writes(_value) => Source::TransactionLedger,
        Entry::HeadStoreBytes(_value) => Source::HeadStore,
        Entry::Answered(_status) => Source::AnswerLedger,
        Entry::GateTimeouts(_value) => Source::GateTimeouts,
    }
}

/// The additive delta of an entry, or `None` for an entry that is not an additive meter.
pub(super) fn amount(entry: &Entry) -> Option<u64> {
    match entry {
        Entry::CpuSeconds(value)
        | Entry::EgressBytes(value)
        | Entry::IngressBytes(value)
        | Entry::Reads(value)
        | Entry::Acts(value)
        | Entry::Writes(value)
        | Entry::HeadStoreBytes(value)
        | Entry::GateTimeouts(value) => Some(*value),
        Entry::Wake | Entry::Pause | Entry::Answered(_) => None,
    }
}
