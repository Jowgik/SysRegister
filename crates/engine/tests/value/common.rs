//! What the value checks share beside the fixture (founder-rulings.md#the-test): the world of these checks, a wall that is its own
//! project and declares two measures, whose agent kind states `AGENT_STATE` and describes the world's attribute, the kinds of its
//! units, and the rows read back. Checks use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id::Uuid;
use engine::command::{Command, Starting};
use engine::writer::{Clock, Writer};
use record::state::VersionRow;
use record::value::{HoldingRow, Sides};
use store::record::value::HoldingColumn;
use support::failure::Failure;
use transaction::Header;
use unit::records::Entity;
use unit::shelf::Version;
pub(crate) use fixture::held::{Holder, kind_name, path};
pub(crate) use fixture::lane::{Lane, lane, rows};
pub(crate) use fixture::outcome::{applied, denied, ok, run};
pub(crate) use fixture::world::World;

/// The two sides of each kind of unit the checks start: a kind that declares value and lets its units neither owe nor hold is
/// unsatisfiable (the shelf refuses it), so it is no kind of a unit.
pub(crate) const KINDS: [Sides; 3] = [World::sides(true, true), World::sides(false, true), World::sides(true, false)];

/// How many commands `ValueWorld::setup` holds: the declaration of the measures and the move to each kind.
pub(crate) const SETUP: usize = KINDS.len() + 1;

/// What the world of the value checks holds beside the fixture's.
pub(crate) trait ValueWorld: Sized {
    /// A world that is its own project and measures a second measure beside its own, whose agent kind states `AGENT_STATE` and
    /// describes the world's attribute.
    fn new() -> Self;

    /// The second measure the world's first command declares.
    fn other(&self) -> Result<Uuid, Failure>;

    /// The Entity kind of the units whose sides are `sides`, declaring both measures of the world.
    fn kind_of(&self, sides: Sides) -> Result<Version<Entity>, Failure>;

    /// The commands that bring the wall to where its units can start: the first declares the world's two measures, then the wall
    /// moves to the kind of each pair of sides.
    async fn setup(&self) -> Result<Vec<Command>, Failure>;

    /// The start of a unit of this world of the kind with `sides`, with one fact and no value: the engine issued its unit's id.
    fn starting_valued(&self, sides: Sides) -> Result<(Starting, Holder), Failure>;

    /// Start a unit on `writer` and return the id the engine issued to it.
    async fn began(&self, writer: &Writer, sides: Sides, what: &str) -> Result<Holder, Failure>;
}

impl ValueWorld for World {
    fn new() -> Self {
        let mut world = Self::mounting();
        world.also_measured = vec![base::id::issue()];
        world
    }

    fn other(&self) -> Result<Uuid, Failure> {
        self.also_measured.first().copied().ok_or_else(|| Failure::missing("second measure", &self.also_measured))
    }

    fn kind_of(&self, sides: Sides) -> Result<Version<Entity>, Failure> {
        self.kind_measuring(kind_name(&sides), sides,&[self.measure, self.other()?])
    }

    async fn setup(&self) -> Result<Vec<Command>, Failure> {
        let mut commands: Vec<Command> = vec![self.bootstrap()?.into()];
        let covers = self.covers()?;
        for sides in KINDS {
            commands.push(self.moves_by(&self.kind_of(sides)?, &covers, "moves to the kind of a unit").await?);
        }
        Ok(commands)
    }

    fn starting_valued(&self, sides: Sides) -> Result<(Starting, Holder), Failure> {
        self.starting_under(self.kind_of(sides)?)
    }

    async fn began(&self, writer: &Writer, sides: Sides, what: &str) -> Result<Holder, Failure> {
        let (starting, holder) = self.starting_valued(sides)?;
        ok(writer.apply(self.command("start", Vec::new())?.starting(starting)).await, what)?;
        Ok(holder)
    }
}

/// A lane of one world with its wall's one writer founded on `clock`, the engine issuing the wall; the origin's public key and the
/// world's founding act are written in one transaction.
pub(crate) async fn founded(world: &mut World, clock: Clock) -> Result<(Lane, Writer), Failure> {
    let lane = lane().await?;
    let writer = lane.found(world, clock).await?;
    Ok((lane, writer))
}

/// A lane of one world with its wall's one writer founded on the system clock, the world's first command applied.
pub(crate) async fn one(world: &mut World) -> Result<(Lane, Writer), Failure> {
    let (lane, writer) = founded(world, Clock::System).await?;
    for command in world.setup().await? {
        ok(writer.apply(command).await, "the world's measures are declared and its wall moves to the kinds of its units")?;
    }
    Ok((lane, writer))
}

/// A second lane of the same world on a fresh database under the first lane's key service, its wall founded again with the
/// founding act of the first and replayed on `clock`.
pub(crate) async fn reopened(first: &Lane, world: &World, by: &Header<engine::cause::Cause, base::mark::Read>, clock: Clock) -> Result<(Lane, Writer), Failure> {
    let lane = first.sharing().await?;
    let writer = lane.refound(world, by, clock).await?;
    Ok((lane, writer))
}

/// A recorded transaction of the wall: what a writer reopening the wall takes the wall from.
pub(crate) async fn recorded(lane: &Lane, by: &Writer) -> Result<Header<engine::cause::Cause, base::mark::Read>, Failure> {
    fixture::lane::recorded(&lane.walls, by).await
}

/// Every holding row the wall has, in the order of its transactions and lines.
pub(crate) async fn holdings(lane: &Lane, by: &Writer) -> Result<Vec<HoldingRow<base::mark::Read>>, Failure> {
    let mut held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, by, HoldingColumn::Table).await?;
    held.sort_by_key(|row| (row.tx(), row.line()));
    Ok(held)
}

/// Every version row the wall has.
pub(crate) async fn versions(lane: &Lane, by: &Writer) -> Result<Vec<VersionRow<base::mark::Read>>, Failure> {
    rows(&lane.walls, by, store::record::state::VersionColumn::Table).await
}
