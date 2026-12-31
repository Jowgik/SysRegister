//! The beginning of a developer's keys on a wall.

use super::seat::Seat;
use super::whole::Keeper;
use crate::keys::Half;
use crate::{Front, Opened};
use action::operation::Operation;
use base::mark::Read as Marked;
use contract::founding::Founder;
use contract::refusal::Refusal;
use contract::state::State;
use engine::command::{NewGrant, Starting};
use engine::read::Read;
use store::record::start::StartColumn;
use store::stored::Cell;

impl Front {
    /// Each of `halves` begun by `keeper` on the wall `opened` that does not hold it. A wall the developer founded with a key of their own
    /// holds no keeper, and no key is begun on it. A key that carries metadata and signs as its own agent has that agent started under the
    /// project's Agent kind and given the grants its role permits, on this wall, before its key is begun: one key never signs for two
    /// agents, and each wall holds the actor's own agent and scoped grants.
    pub(crate) async fn begun(&self, opened: &Opened, keeper: &Keeper, halves: &[Half]) -> Result<(), Refusal> {
        let Some(seat) = self.seat(opened, keeper).await? else { return Ok(()) };
        let held = self.wall_keys(opened).await?;
        for half in halves {
            if !held.holds(half.key()) {
                self.agent_ready(opened, keeper, &seat, half).await?;
                let _begun = Refusal::applied(&opened.writer.apply(keeper.begins(&seat, half.clone())?).await?)?;
            }
        }
        Ok(())
    }

    /// The key's own agent started on the wall `opened` and given the grants its role permits, once: a key of the wall's first agent
    /// (one begun before keys carried metadata) needs neither.
    async fn agent_ready(&self, opened: &Opened, keeper: &Keeper, seat: &Seat, half: &Half) -> Result<(), Refusal> {
        let Some(meta) = half.meta() else { return Ok(()) };
        let agent = half.agent();
        if agent == seat.agent() {
            return Ok(());
        }
        let starting = Starting::of_version_as(&Founder::agent_kind(keeper.project())?, agent)?.stating(State::Active.stated()?);
        let started = Read::<record::start::Start<Marked>>::of()?.equals(StartColumn::Unit, Cell::Id(agent));
        let starts: Vec<record::start::Start<Marked>> = self.walls(&opened.environment).select(&opened.writer, &started).await?;
        if starts.is_empty() {
            let command = keeper.signs(seat, "starts the agent of a key")?.starting(starting.clone());
            let _started = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        let held = self.operations_held(opened, agent).await?;
        let mut lacking: Vec<Operation> = Vec::new();
        for operation in engine::grant::operations() {
            if engine::grant::role_permits(meta.role(), &operation) && !held.contains(&operation.number()) {
                lacking.push(operation);
            }
        }
        if !lacking.is_empty() {
            let mut command = keeper.signs(seat, "grants the agent of a key its role")?;
            for operation in lacking {
                command = command.creating_grant(&NewGrant::new(operation, &starting))?;
            }
            let _granted = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        Ok(())
    }
}
