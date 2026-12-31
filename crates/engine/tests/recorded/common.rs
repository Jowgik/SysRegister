//! What the record tests share beside the fixture (founder-rulings.md#the-test): the world of these tests, a wall that is its own
//! project, whose agent kind states `AGENT_STATE` and describes the world's attribute, and the kinds of the units that hold value in
//! its one measure. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use engine::command::Command;
use engine::writer::{Clock, Writer};
use record::value::Sides;
use support::failure::Failure;
use unit::records::Entity;
use unit::shelf::Version;
pub(crate) use fixture::held::{Holder, kind_name, path};
pub(crate) use fixture::lane::{Lane, lane};
pub(crate) use fixture::outcome::run;
pub(crate) use fixture::world::World;

/// What the world of the record tests holds beside the fixture's.
pub(crate) trait RecordedWorld: Sized {
    /// A world that is its own project, whose agent kind states `AGENT_STATE` and describes the world's attribute.
    fn new() -> Self;

    /// The Entity kind of the units whose sides are `sides`, declaring the world's measure.
    fn kind_of(&self, sides: Sides) -> Result<Version<Entity>, Failure>;

    /// A command that moves `minor` into `unit` (a negative number takes it out): one path from the treasury, and nothing else.
    fn change(&self, unit: &Holder, minor: i64) -> Result<Command, Failure>;
}

impl RecordedWorld for World {
    fn new() -> Self {
        Self::mounting()
    }

    fn kind_of(&self, sides: Sides) -> Result<Version<Entity>, Failure> {
        self.kind_measuring(kind_name(&sides), sides, &[self.measure])
    }

    fn change(&self, unit: &Holder, minor: i64) -> Result<Command, Failure> {
        let treasury = Holder { unit: self.treasury()?, kind: self.kind_of(Self::sides(true, true))? };
        self.command("change", vec![path(self.measure, minor, &treasury, unit)?])
    }
}

/// A lane of one world with its wall's one writer founded on `clock`: the engine issues the wall and the world takes it from
/// the writer; the treasury, of the kind that may owe and hold, is made once the wall is known.
pub(crate) async fn founded(world: &mut World, clock: Clock) -> Result<(Lane, Writer), Failure> {
    let lane = lane().await?;
    let writer = lane.found(world, clock).await?;
    world.treasury = Some(world.starting_under(world.kind_of(World::sides(true, true))?)?.0);
    Ok((lane, writer))
}
