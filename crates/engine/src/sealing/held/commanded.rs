//! What a failing act's stored command tells.

use crate::command::Command;

/// What a failing act's stored command tells.
#[derive(Debug)]
pub enum Commanded {
    /// The command, read whole: what it touched is named from it.
    Read(Box<Command>),
    /// No command reads for the act, or none is stored: what it touched cannot be named from it, and the act is held out by its own
    /// transaction (`Told::unread`).
    Unread,
}
