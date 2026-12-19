//! The batch a batch waits for before it is sent.

/// The batch that must have committed before a batch is sent, because it writes a row the batch holds a reference to, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Waits {
    /// The batch waits for no earlier batch.
    Nothing,
    /// The batch waits for this one.
    For(u64),
}

impl Waits {
    /// This wait, or the batch `id` when it is later: a batch waits for the latest batch it needs.
    pub(super) const fn and(self, id: u64) -> Self {
        match self {
            Self::For(was) if was >= id => Self::For(was),
            Self::For(_) | Self::Nothing => Self::For(id),
        }
    }
}
