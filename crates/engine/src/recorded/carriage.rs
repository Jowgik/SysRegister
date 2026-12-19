//! What a stored act's command says of a kind version.

use crate::kind_rules::carried::Restored;
use crate::kind_rules::refusal::Rule;
use crate::refusal::Refusal;

/// What a stored act's command says of a kind version (`Act::carriage`): the cases a reader of the record's versions meets, each
/// named, so a reader that lists the acts that carry a version decides each case by a match.
#[derive(Debug, Clone)]
pub enum Carriage {
    /// The command's action states no carried version.
    Plain,
    /// The command's action carries this version: the project's declaring act or a wall's move.
    Carried(Box<Restored>),
    /// The command's action states the act number of a carried version, and the version does not read back: the rule it breaks, which
    /// the act's own refusal names.
    Unread(Rule),
    /// A written command whose body the parse refuses whole before any action is made: its action states nothing, and the act's own
    /// refusal is this one.
    Unparsed(Refusal),
}
