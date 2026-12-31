//! The act that starts a wall's platform administration agent.

use crate::command::founds::Founds;
use crate::command::starting::Starting;
use crate::command::whole::Command;

impl Command {
    /// The command starts `agent`, a unit of the wall's Agent kind, as the wall's platform administration agent (ADR 0017; founder,
    /// 2026-12-21: "then C"): the start is the act's, and the act is `Founds::Administers` of that unit, the one place the wall learns
    /// it from (`Timed::founded`). Its grants and its key are given by acts of the wall like any agent's, and checked like any.
    #[must_use]
    pub fn administered_by(mut self, agent: Starting) -> Self {
        let unit = agent.unit();
        self.content = self.content.starting(agent);
        self.content.founds = Founds::Administers(unit);
        self
    }
}
