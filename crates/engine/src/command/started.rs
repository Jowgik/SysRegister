//! Who started a command's trigger.

use crate::command::initiated::Initiated;

/// Who started a command's trigger (`Command::started`): the writer, for a kind, with the trigger it started, or an origin that signed it.
#[derive(Debug, Clone)]
pub enum Started<'a> {
    /// The writer started the trigger for the kind that caused it.
    ByKind(&'a Initiated),
    /// An origin signed the trigger.
    ByOrigin,
}
