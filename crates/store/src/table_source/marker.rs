//! A marker line.

use std::path::PathBuf;

/// A marker line, whose inside is what stands between the macro's parentheses.
#[derive(Debug)]
pub struct Marker {
    pub(super) path: PathBuf,
    pub(super) kind: Kind,
    pub(super) inside: String,
}

/// Which macro a marker line names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A `crate::schema!` line: a table, with its create step when it has one.
    Table,
    /// A `crate::step!` line: a create step for a table outside `table.rs`.
    Step,
}
