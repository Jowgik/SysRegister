//! What an act is to its wall.

use base::id::Uuid;

/// What an act is to its wall, held once: an act of a founded wall, or the wall's founding act with the automation agent it starts,
/// when it starts one (founder, 2026-11-19: "the wall's automation agent, granted at founding"). Only the founding case has a place
/// for an automation agent, so no other act can name one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Founds {
    /// An act of a wall its founding act founded.
    Not,
    /// The wall's founding act, which starts no automation agent.
    Wall,
    /// The wall's founding act, which starts this agent as the wall's automation agent.
    Automated(Uuid),
}
