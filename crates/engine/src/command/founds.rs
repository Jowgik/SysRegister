//! What an act is to its wall.

use base::id::Uuid;

/// What an act is to its wall, held once: an act of a founded wall, the wall's founding act with the automation agent it starts, when
/// it starts one (founder, 2026-11-19: "the wall's automation agent, granted at founding"), or the act of a founded wall that starts
/// the wall's platform administration agent (ADR 0017; founder, 2026-12-21: "then C"). Only the founding cases have a place for an
/// automation agent and only `Administers` names an administration agent, so no other act can name either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Founds {
    /// An act of a wall its founding act founded.
    Not,
    /// The wall's founding act, which starts no automation agent.
    Wall,
    /// The wall's founding act, which starts this agent as the wall's automation agent.
    Automated(Uuid),
    /// An act of a founded wall that starts this agent as the wall's platform administration agent: the agent Jowgik's administration
    /// acts and reads as on the wall, under its own key and grants (design.md section 8: "Jowgik holds admin privilege over every
    /// organization"). A wall starts one, once (`Applying::administered`).
    Administers(Uuid),
}
