//! Why a file the front keeps in the product's folder (`<SREG_PRODUCT_DIR>`) was not written or read: a service file under `service/`
//! (ADR 0005 sections 4 to 8; docs/defects.md row 126) or the usage ledger under `usage/` (ADR 0008). One refusal and one code per
//! cause, JG1900 to JG1906, each carrying the system's `std::io::ErrorKind` or the JSON error's category where the cause has one, so a
//! webhook registration, a readiness run or a usage read that fails says which step failed and why, never the one fieldless JG608 of
//! the engine.
//!
//! This file is the index, and holds the list of refusals with their codes and words.

mod cause;
pub mod line_fault;

pub use line_fault::LineFault;

use engine::words::Words;
use serde_json::error::Category;
use std::io::ErrorKind;

/// Why the front did not write or read a service file. One variant and one code per cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The front holds no product folder: `SREG_PRODUCT_DIR` is not set, so it keeps no service file.
    FolderUnset,
    /// A service line could not be written as JSON: the JSON error's category.
    LineUnmade(Category),
    /// The `service` folder could not be made under the product folder: the system's error.
    FolderUnmade(ErrorKind),
    /// The service file could not be opened to append: the system's error.
    FileUnopened(ErrorKind),
    /// The service line could not be appended to its opened file: the system's error.
    FileUnwritten(ErrorKind),
    /// A service file, or the usage ledger, is present and could not be read or folded: the system's error (`InvalidData` for a
    /// ledger line that is not a usage entry).
    FileUnread(ErrorKind),
    /// A line of a service file is not the line its route keeps: its number and the JSON error's category.
    LineUnread(LineFault),
}

base::coded! {
    Refusal passes []
    carries [
        LineUnmade = base::Code::LineUnmade,
        FolderUnmade = base::Code::FolderUnmade,
        FileUnopened = base::Code::FileUnopened,
        FileUnwritten = base::Code::FileUnwritten,
        FileUnread = base::Code::FileUnread,
        LineUnread = base::Code::LineUnread,
    ]
    FolderUnset = base::Code::FolderUnset,
}

impl Refusal {
    /// What the refusal says and the next step.
    #[must_use]
    pub const fn words(&self) -> Words {
        match self {
            Self::FolderUnset => Words::new("The front holds no product folder (SREG_PRODUCT_DIR is not set), so it keeps no webhook file.", "Report it to the operator of the front: the host sets SREG_PRODUCT_DIR to the product's folder."),
            Self::LineUnmade(_) => Words::new("The service line could not be written as JSON, so nothing was kept; the cause names the JSON error's category.", "Report it to the operator of the front with the request."),
            Self::FolderUnmade(_) => Words::new("The front could not make the service folder in the product's folder; the cause names the system's error.", "Report it to the operator of the front: the product's folder must belong to the front's system user, which makes service/ in it."),
            Self::FileUnopened(_) => Words::new("The front could not open its service file to append to it; the cause names the system's error.", "Report it to the operator of the front: the service folder and its files must belong to the front's system user."),
            Self::FileUnwritten(_) => Words::new("The front opened its service file and could not append the line; the cause names the system's error.", "Report it to the operator of the front: the product's disk may be full or failing."),
            Self::FileUnread(_) => Words::new("The front could not read its file in the product's folder, a service file or the usage ledger; the cause names the system's error.", "Report it to the operator of the front: the product's folder and its files must be readable by the front's system user, and invalid data means a file was changed outside the front."),
            Self::LineUnread(_) => Words::new("A line of the service file is not the line its route keeps; the cause names the line's number and the JSON error's category.", "Report it to the operator of the front: the file was changed outside the front."),
        }
    }
}
