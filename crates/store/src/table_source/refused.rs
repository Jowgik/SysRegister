//! Why the markers make no block, or a committed file holds none.

use std::path::PathBuf;

/// Why a block was not read, made or written, each cause its own case.
#[derive(Debug)]
pub enum Refused {
    /// A file or a folder could not be read or written.
    File(PathBuf, std::io::Error),
    /// The line that says a block was written could not be written to the standard output.
    Output(std::io::Error),
    /// The committed source has no such line where the block needs it: the line.
    LineMissing(&'static str),
    /// A table marker is not `Ident = number => "name" => "doc"` with an optional
    /// `; step Case = number, Kept, Compat, "description", builder`.
    Marker {
        /// The file the marker is in.
        path: PathBuf,
        /// What stands between the macro's parentheses.
        inside: String,
    },
    /// A create step is not `Case = number, Kept, Compat, "description", builder`.
    Step {
        /// The file the marker is in.
        path: PathBuf,
        /// What stands between the macro's parentheses.
        inside: String,
    },
    /// Two create steps have one number.
    StepNumberTwice {
        /// The number.
        number: i64,
        /// The first step's line.
        first: String,
        /// The second step's case.
        second: String,
    },
    /// No marker under the folder gives a create step.
    NoStep(PathBuf),
    /// Two markers have one table name.
    NameTwice {
        /// The name.
        name: String,
        /// The first table's ident.
        first: String,
        /// The second table's ident.
        second: String,
    },
    /// Two markers have one table number.
    NumberTwice {
        /// The number.
        number: i64,
        /// The first table's ident.
        first: String,
        /// The second table's ident.
        second: String,
    },
    /// Two markers have one ident.
    IdentTwice {
        /// The ident.
        ident: String,
        /// The first table's name.
        first: String,
        /// The second table's name.
        second: String,
    },
    /// No marker under the folder gives a table.
    NoTable(PathBuf),
}
