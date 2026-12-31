//! Is who appends a usage event.

/// Who appends a usage event: one append-only segment file per source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The host agent's wake and pause records.
    AwakeLedger,
    /// Per-product system-user CPU accounting.
    CgroupCpu,
    /// The host gate's count of the bytes a product's front sent its clients, one line per connection.
    NetEgress,
    /// The host gate's count of the bytes a product's clients sent its front, one line per connection.
    NetIngress,
    /// The front's request ledger.
    RequestLedger,
    /// The engine's transaction ledger.
    TransactionLedger,
    /// The bytes the product's sealer uploaded to the head store, one line per written head: a count of its own, never added into the
    /// net egress segment (founder, 2026-12-16: "keep them as separate count").
    HeadStore,
    /// The front's count of the requests it answered, one line per request of a proven key within its limit. It is a segment of its own,
    /// so a host or a front built before it reads every other segment as it did.
    AnswerLedger,
    /// The host gate's count of the connections it ended at a deadline (docs/defects.md row 133). It began after usage moved to the
    /// database, so no segment file of it was ever written.
    GateTimeouts,
}
