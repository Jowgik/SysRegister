//! The names the held step reads by.

use sea_query::Iden;

/// The names the held step reads the ordered fact and its unit's version by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ordered {
    /// The ordered fact's line.
    Line,
    /// The version of its unit that line was written in.
    Version,
}

impl Iden for Ordered {
    fn unquoted(&self) -> &str {
        match self {
            Self::Line => "ordered_line",
            Self::Version => "ordered_version",
        }
    }
}
