//! Is what the awake ledger says of a latest event.

/// The latest wake or pause at or before the end of a span, as the awake ledger holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LastAt {
    /// The awake ledger is absent, so nothing is known of the event.
    Unknown,
    /// The awake ledger holds no such event.
    Never,
    /// The latest event, in microseconds since 1970-01-01T00:00:00Z.
    At(i64),
}

impl LastAt {
    /// What a ledger that is held says: its latest event's time, or that it holds none.
    pub(super) const fn held(event: Option<i64>) -> Self {
        match event {
            Some(micros) => Self::At(micros),
            None => Self::Never,
        }
    }
}
