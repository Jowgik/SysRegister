//! What an effect is.

/// What a statement does: it changes the record, or it does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// The statement changes nothing.
    Nothing,
    /// The statement changes a holding or a fact.
    Changes,
}

impl Effect {
    /// This effect and another together: a change in either is a change.
    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        match (self, other) {
            (Self::Nothing, Self::Nothing) => Self::Nothing,
            (Self::Changes, Self::Nothing | Self::Changes) | (Self::Nothing, Self::Changes) => Self::Changes,
        }
    }
}
