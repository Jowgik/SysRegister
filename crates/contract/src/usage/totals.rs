//! Is the meters one span of the ledger sums to.

use crate::usage::answered::Answered;
use crate::usage::awake::Spent;
use crate::usage::requests::Requested;
use std::time::Duration;

/// The meters one span of the ledger sums to, one field a source: `None` when the source's segment is absent, so all its meters are
/// unknown together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totals {
    /// How the product spent the span; `None` means the awake ledger is absent.
    pub(crate) spent: Option<Spent>,
    /// CPU time used in the span; `None` means the cgroup CPU segment is absent.
    pub(crate) cpu: Option<Duration>,
    /// Bytes sent out in the span; `None` means the net egress segment is absent.
    pub(crate) egress: Option<u64>,
    /// Bytes received in the span; `None` means the net ingress segment is absent.
    pub(crate) ingress: Option<u64>,
    /// What was asked in the span; `None` means the request ledger segment is absent.
    pub(crate) requested: Option<Requested>,
    /// Writes made in the span; `None` means the transaction ledger segment is absent.
    pub(crate) writes: Option<u64>,
    /// Bytes the sealer uploaded to the head store in the span; `None` means the head store segment is absent.
    pub(crate) head_store: Option<u64>,
    /// Requests answered to a proven key within its limit in the span; `None` means the answer ledger is absent or began after the span.
    pub(crate) answered: Option<Answered>,
    /// Connections the host's gate ended at a deadline in the span; `None` means the gate counted none.
    pub(crate) gate_timeouts: Option<u64>,
}

impl Totals {
    /// The totals of no ledger: every meter unknown.
    #[must_use]
    pub const fn unknown() -> Self {
        Self {
            spent: None,
            cpu: None,
            egress: None,
            ingress: None,
            requested: None,
            writes: None,
            head_store: None,
            answered: None,
            gate_timeouts: None,
        }
    }
}
