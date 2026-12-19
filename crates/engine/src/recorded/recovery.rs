//! What a recovery made.

/// What a recovery made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovery {
    pub(super) root: [u8; 32],
    pub(super) units: usize,
    pub(super) acts: usize,
}

impl Recovery {
    /// The wall's root the stored changes give.
    #[must_use]
    pub const fn root(&self) -> [u8; 32] {
        self.root
    }

    /// How many units the changes made.
    #[must_use]
    pub const fn units(&self) -> usize {
        self.units
    }

    /// How many acts were applied.
    #[must_use]
    pub const fn acts(&self) -> usize {
        self.acts
    }
}
