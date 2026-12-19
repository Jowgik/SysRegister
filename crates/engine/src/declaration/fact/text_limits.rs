//! The limits of a text.

use super::choices::Choices;
use super::class::Class;
use super::span::Span;
use std::collections::BTreeSet;

/// The limits of a text: its format, its length in characters, and the values it may take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLimits {
    pub(super) format: BTreeSet<Class>,
    pub(super) length: Span,
    pub(super) choices: Choices,
}

impl TextLimits {
    /// The format.
    #[must_use]
    pub const fn format(&self) -> &BTreeSet<Class> {
        &self.format
    }

    /// The length in characters.
    #[must_use]
    pub fn length(&self) -> Span {
        self.length.clone()
    }

    /// The values a fact may take.
    #[must_use]
    pub const fn choices(&self) -> &Choices {
        &self.choices
    }
}
