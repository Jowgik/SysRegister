//! Is the meters one span of the ledger sums to.

/// The meters one span of the ledger sums to: `None` when the source's segment is absent, so its meters are unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totals {
    /// Seconds the product was awake in the span; `None` means the awake ledger is absent.
    pub(crate) awake_seconds: Option<u64>,
    /// Seconds the product was paused in the span; `None` means the awake ledger is absent.
    pub(crate) paused_seconds: Option<u64>,
    /// CPU seconds used in the span; `None` means the cgroup CPU segment is absent.
    pub(crate) cpu_seconds: Option<u64>,
    /// Bytes sent out in the span; `None` means the net egress segment is absent.
    pub(crate) egress_bytes: Option<u64>,
    /// Bytes received in the span; `None` means the net ingress segment is absent.
    pub(crate) ingress_bytes: Option<u64>,
    /// Reads served in the span; `None` means the request ledger segment is absent.
    pub(crate) reads: Option<u64>,
    /// Acts applied in the span; `None` means the request ledger segment is absent.
    pub(crate) acts: Option<u64>,
    /// Writes made in the span; `None` means the transaction ledger segment is absent.
    pub(crate) writes: Option<u64>,
    /// Bytes the sealer uploaded to the head store in the span; `None` means the head store segment is absent.
    pub(crate) head_store_bytes: Option<u64>,
    /// Requests answered to a proven key within its limit in the span; `None` means the answer ledger is absent or began after the span.
    pub(crate) requests: Option<u64>,
    /// Of `requests`, those answered 4xx; `None` as `requests` is.
    pub(crate) client_errors: Option<u64>,
    /// Of `requests`, those answered 5xx; `None` as `requests` is.
    pub(crate) server_errors: Option<u64>,
}

impl Totals {
    /// The totals of no ledger: every meter unknown.
    #[must_use]
    pub const fn unknown() -> Self {
        Self {
            awake_seconds: None,
            paused_seconds: None,
            cpu_seconds: None,
            egress_bytes: None,
            ingress_bytes: None,
            reads: None,
            acts: None,
            writes: None,
            head_store_bytes: None,
            requests: None,
            client_errors: None,
            server_errors: None,
        }
    }
}
