//! Why an act's command cannot be read back.

use crate::recorded::fault::Fault;
use crate::refusal::Refusal;

/// Why an act's command cannot be read back: none is stored, or the stored bytes are no command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// No command is stored with the act.
    Missing,
    /// The stored command cannot be read back.
    Unreadable(Refusal),
}

/// A command that cannot be read back, as a reader of the record outside the determinism check is refused: no command stored is
/// `CommandMissing` (JG687), and bytes that are no command are their own refusal.
impl From<Unkept> for Refusal {
    fn from(unkept: Unkept) -> Self {
        match unkept {
            Unkept::Missing => Fault::CommandMissing.into(),
            Unkept::Unreadable(refusal) => refusal,
        }
    }
}
