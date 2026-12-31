//! The wall's platform administration agent.

use base::id::Uuid;

/// The wall's platform administration agent (ADR 0017; founder, 2026-12-21: "then C"): the one an act of the wall started
/// (`Founds::Administers`), or none started yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Administration {
    /// The agent the wall started as its administration agent.
    Agent(Uuid),
    /// The wall started none.
    Unstarted,
}
