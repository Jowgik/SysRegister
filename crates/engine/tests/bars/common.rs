//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it. The world is the fixture's mounting world
//! (`fixture::World::mounting`); what only these tests do with it, naming in the units' kinds what they declare as they go, is `Bars`.

use engine::declaration::fact::FactDeclaration;
use engine::command::{Command, Declare};
use engine::outcome::Applied;
use engine::walls::Walls;
use engine::writer::Writer;
use base::id::Uuid;
use fixture::world::Grown;
pub(crate) use fixture::lane::{Lane, Walled, count, fresh, lane, lane_of, outside_count, recorded, rows, trigger_of, unsigned};
pub(crate) use fixture::image::{Image, image, triggers};
pub(crate) use fixture::outcome::{denied, refused};
pub(crate) use fixture::lane::founded;
pub(crate) use fixture::shared::{node_open, node_under};
pub(crate) use fixture::outcome::{applied, ok, run, shown};
pub(crate) use fixture::world::{AGENT, World};
pub(crate) use fixture::mounted::{Mounting, one};
pub(crate) use fixture::carry::Project;

/// Keep `declaration`, the one a test made for an attribute it names in the units' kinds, as part of the proof the kinds' moves hold.
fn grows(world: &World, declaration: &FactDeclaration) -> Result<(), String> {
    let mut kept = world.grown_facts.lock().map_err(shown)?;
    if !kept.iter().any(|each| each.attribute() == declaration.attribute()) {
        kept.push(declaration.clone());
    }
    Ok(())
}

/// Read from the wall which of the attributes `world` named have a declaration no more: each declaration row of the attribute has
/// an end row naming it.
async fn reads_ended(world: &World, walls: &Walls, writer: &Writer) -> Result<(), String> {
    use engine::declaration::end::{Declared, Ended};
    let declared: Vec<engine::declaration::fact::FactDeclarationRow<base::mark::Read>> = rows(walls, writer, store::declaration::fact::FactDeclarationColumn::Table).await?;
    let ends: Vec<engine::declaration::fact::FactEndRow<base::mark::Read>> = rows(walls, writer, store::declaration::end::Ends::Fact).await?;
    let grown = world.grown.lock().map_err(shown)?.clone();
    let mut ended = Vec::new();
    for each in grown {
        let Grown::Attribute(attribute) = each else { continue };
        let mut standing = false;
        for row in declared.iter().filter(|row| row.declaration().attribute() == attribute) {
            let ending = engine::declaration::end::Ending::parse(&row.tx().to_string(), row.line()).map_err(shown)?;
            standing |= !ends.iter().any(|end| end.ends() == ending);
        }
        if !standing {
            ended.push(attribute);
        }
    }
    *world.ended.lock().map_err(shown)? = ended;
    Ok(())
}

/// Move the wall of `world` to the units' kinds naming `named`, which a declaration stands for; it names each once.
async fn names(world: &World, walls: &Walls, writer: &Writer, named: Grown) -> Result<(), String> {
    reads_ended(world, walls, writer).await?;
    {
        let mut grown = world.grown.lock().map_err(shown)?;
        if grown.contains(&named) {
            return Ok(());
        }
        grown.push(named.clone());
    }
    if let Grown::Measure(held) = named {
        world.mounted()?.measure(held).await?;
    }
    for moving in world.moves_to_valued_kinds().await? {
        ok(writer.apply(moving).await, "the wall moves to the units' kinds naming the declaration")?;
    }
    Ok(())
}

/// What only the bars tests do with a world: name in the units' kinds what they declare after the founding, and move to the kinds of
/// their acts.
pub(crate) trait Bars {
    /// Apply `declaration` on its own command, then move the wall to the units' kinds naming what it declares: the one order a kind
    /// takes (it names only declared attributes and measures), so a unit started after this may state the attribute or hold in the
    /// measure.
    fn declares_and_names(&self, walls: &Walls, writer: &Writer, what: &str, declaration: Declare) -> impl std::future::Future<Output = Result<Applied, String>>;

    /// The acts that move a wall to the units' kinds naming `attribute`, for a test that builds its commands before it applies any: it
    /// names the attribute once, so the kinds `valued_version` gives from here on name it.
    fn names_by_acts(&self, declaration: &FactDeclaration) -> impl std::future::Future<Output = Result<Vec<Command>, String>>;

    /// Move the wall to the units' kinds that may state the attribute of `declaration`, which that declaration stands for.
    fn names_attribute(&self, walls: &Walls, writer: &Writer, declaration: &FactDeclaration) -> impl std::future::Future<Output = Result<(), String>>;

    /// Move the wall to the units' kinds that may hold value in `held`, which a declaration stands for.
    fn names_measure(&self, walls: &Walls, writer: &Writer, held: Uuid) -> impl std::future::Future<Output = Result<(), String>>;

    /// The act that moves the wall to `version`, a kind of an act that names the attribute of `declaration`, which the wall declares:
    /// the proof of the move holds that declaration beside the founding's, as a kind names only attributes a declaration stands for.
    /// The project declares the version first.
    fn moves_to_act_kind<B: unit::shelf::Body + Clone>(&self, declaration: &FactDeclaration, version: &unit::shelf::Version<B>) -> impl std::future::Future<Output = Result<Command, String>>;
}

impl Bars for World {
    async fn declares_and_names(&self, walls: &Walls, writer: &Writer, what: &str, declaration: Declare) -> Result<Applied, String> {
        let named = match &declaration {
            Declare::Fact(fact) => {
                grows(self, fact)?;
                Some(Grown::Attribute(fact.attribute()))
            }
            Declare::Measure(held) => Some(Grown::Measure(*held)),
            Declare::Kind(_statement) => None,
        };
        let done = applied(writer.apply(self.declaring(what)?.declaring(declaration)).await, what)?;
        if let Some(each) = named {
            names(self, walls, writer, each).await?;
        }
        Ok(done)
    }

    async fn names_by_acts(&self, declaration: &FactDeclaration) -> Result<Vec<Command>, String> {
        let attribute = declaration.attribute();
        grows(self, declaration)?;
        {
            let mut grown = self.grown.lock().map_err(shown)?;
            if grown.contains(&Grown::Attribute(attribute)) {
                return Ok(Vec::new());
            }
            grown.push(Grown::Attribute(attribute));
        }
        self.moves_to_valued_kinds().await
    }

    async fn names_attribute(&self, walls: &Walls, writer: &Writer, declaration: &FactDeclaration) -> Result<(), String> {
        grows(self, declaration)?;
        names(self, walls, writer, Grown::Attribute(declaration.attribute())).await
    }

    async fn names_measure(&self, walls: &Walls, writer: &Writer, held: Uuid) -> Result<(), String> {
        names(self, walls, writer, Grown::Measure(held)).await
    }

    async fn moves_to_act_kind<B: unit::shelf::Body + Clone>(&self, declaration: &FactDeclaration, version: &unit::shelf::Version<B>) -> Result<Command, String> {
        grows(self, declaration)?;
        self.moves_by(version, &self.covers()?, "moves to a kind of an act").await
    }
}
