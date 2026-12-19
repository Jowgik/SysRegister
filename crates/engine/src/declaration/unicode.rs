//! The Unicode version a text format's tables are written from (design.md 4.3: "the folding table a comparison uses is pinned and
//! sealed with the kind version, so two engines of one version compare identically"; founder-rulings.md, 2026-11-29, his word
//! "B"). A class that reads a Unicode table (`Class::unicode`) names that table by its own bit, so the version is sealed with every
//! format that holds the class: a later Unicode version comes as new classes with new bits and a new case here, and a format
//! sealed with a class keeps that class's table on every engine that reads it.

/// A version of the Unicode Character Database a class's table is written from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unicode {
    /// Unicode 15.1.0: its UnicodeData.txt (the general categories) and DerivedCoreProperties.txt (the property Alphabetic).
    V15_1,
}

impl Unicode {
    /// The version as its major, minor and update numbers.
    #[must_use]
    pub const fn version(self) -> (u8, u8, u8) {
        match self {
            Self::V15_1 => (15, 1, 0),
        }
    }
}
