//! Is the format an export is answered in.

/// The key of the export's query that names its format.
pub const FORMAT: &str = "format";

/// The format an export is answered in, from its query (`Format::parse`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Format 1: the dump to plain Postgres, each kind a table plus its history table.
    Tables,
    /// Format 2: format 1 and the wall's signed history through the dump's act.
    SignedHistory,
}

impl Format {
    /// The format's version number, as the answer's `format` shows it.
    #[must_use]
    pub const fn number(self) -> i64 {
        match self {
            Self::Tables => 1,
            Self::SignedHistory => 2,
        }
    }
}
