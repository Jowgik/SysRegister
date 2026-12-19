//! The names a later line is read by.

use sea_query::Iden;

/// The names the second reading of a table of lines and of the versions table go by, in the select that asks whether a
/// later line of the same unit and the same attribute or measure exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Later {
    /// The table of lines, read again.
    Line,
    /// The versions table, read again.
    Version,
}

impl Iden for Later {
    fn unquoted(&self) -> &str {
        match self {
            Self::Line => "later_line",
            Self::Version => "later_version",
        }
    }
}
