//! What the stale-write and scope tests share beside the fixture (founder-rulings.md#the-test): the world of these tests, whose agent
//! kind states `AGENT_STATE` apart from the world's attribute, the project's declaration of what its kinds name, and the project a
//! founding moves to. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`). The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use base::id::Uuid;
use engine::command::{Declare, DeclaringCommand};
use engine::declaration::fact::FactDeclaration;
use base::id as measure;
pub(crate) use fixture::lane::{Founded, Lane, act_node, count, found, lane, not_granted, rows};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run};
pub(crate) use fixture::world::World;
use support::failure::Failure;
pub(crate) use support::project::sealer_of;

/// What the world of these tests holds beside the fixture's.
pub(crate) trait StaleWorld: Sized {
    /// A world whose agent kind states `AGENT_STATE`, apart from the world's attribute.
    fn new() -> Self;

    /// The command by which this wall, a project, declares `facts` and the measure `held`: everything a kind it then declares names, so
    /// that the carry of that kind is made from a proof of these declarations (`Carried`).
    fn declaring_for(&self, facts: &[FactDeclaration], held: Uuid) -> Result<DeclaringCommand, Failure>;
}

impl StaleWorld for World {
    fn new() -> Self {
        Self::state_apart()
    }

    fn declaring_for(&self, facts: &[FactDeclaration], held: Uuid) -> Result<DeclaringCommand, Failure> {
        let held = measure::parse(&held.to_string())?;
        let mut command = self.declaring("declares what its kinds name")?.declaring(Declare::Measure(held));
        for fact in facts {
            command = command.declaring(Declare::Fact(fact.clone()));
        }
        Ok(command)
    }
}

/// Found on `lane` the project that declares the agent kind, a wall of its own whose founding act declares the kind, and give
/// `world` that project and its declaring act sealed, which `world`'s founding act carries as it moves to the kind (design.md 4.7).
pub(crate) async fn under_project(lane: &Lane, world: &mut World) -> Result<(), Failure> {
    let mut project = World::new();
    project.projecting = true;
    let founded = found(lane, project, &[]).await?;
    let declared = applied(Ok(founded.outcome.clone()), "the project's founding act")?.transaction();
    world.project = founded.world.wall;
    world.declaring = Some(support::declared_by(&lane.walls, &founded.writer, declared, &sealer_of(founded.writer.wall())).await?);
    Ok(())
}
