//! The request-ledger counter a served request appends.

/// Whether a served request appends a request-ledger counter, and which one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted {
    /// No counter: a platform or service write, or the contract.
    None,
    /// One read: the request ledger's `Reads(1)`.
    Reads,
    /// One act: the request ledger's `Acts(1)`.
    Acts,
}
