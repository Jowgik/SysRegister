//! The project a wall moves to the kinds of, declaring each kind version on demand (design.md 4.7: the wall of definitions, with no
//! business data; each wall takes a version by its own sealed move act).

use crate::lane::found_wall;
use crate::outcome::{applied, ok, shown};
use crate::world::World;
use base::id::Uuid;
use engine::command::{Command, Declare};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use base::id as measure;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use support::project::sealer_of;
use unit::shelf::{Body, Version};

/// The project's wall as the walls that move to its kinds hold it: the wall of definitions, its writer, and the sealed acts by which it
/// declared the attributes, the measures and the kind versions so far.
#[derive(Debug)]
pub struct Mounted {
    walls: Arc<Walls>,
    world: World,
    writer: Writer,
    held: Mutex<Held>,
}

/// What the project has declared: its attributes and measures, and each kind version's sealed act, by the kind's name and version.
#[derive(Debug)]
struct Held {
    attributes: BTreeSet<Uuid>,
    measures: BTreeSet<Uuid>,
    sealed: BTreeMap<(String, i64), Declaring>,
}

impl Mounted {
    /// The project declares the measure `held`, once.
    pub async fn measure(&self, held: Uuid) -> Result<(), String> {
        if self.held.lock().map_err(shown)?.measures.contains(&held) {
            return Ok(());
        }
        let declaring = self.world.declaring("the project declares a measure")?.declaring(Declare::Measure(measure::parse(&held.to_string()).map_err(shown)?));
        ok(self.writer.apply(declaring).await, "the project declares a measure")?;
        let _new = self.held.lock().map_err(shown)?.measures.insert(held);
        Ok(())
    }

    /// The act by which the project declared the last of `chain`, the versions of one kind in order, with `declared` standing for the
    /// attributes they name: the attributes it has not declared are declared first, each version not yet declared is declared in turn
    /// (`support::declared_by` seals it), and each one's act is kept for every wall that moves to it.
    pub async fn declared<B: Body + Clone>(&self, chain: &[Version<B>], declared: &[FactDeclaration]) -> Result<Declaring, String> {
        let fresh: Vec<FactDeclaration> = {
            let held = self.held.lock().map_err(shown)?;
            declared.iter().filter(|each| !held.attributes.contains(&each.attribute())).cloned().collect()
        };
        if !fresh.is_empty() {
            let mut declaring = self.world.declaring("the project declares the attributes of a kind")?;
            for each in &fresh {
                declaring = declaring.declaring(Declare::Fact(each.clone()));
            }
            ok(self.writer.apply(declaring).await, "the project declares the attributes of a kind")?;
            self.held.lock().map_err(shown)?.attributes.extend(fresh.iter().map(FactDeclaration::attribute));
        }
        let mut last = None;
        for version in chain {
            let key = (version.name().to_owned(), version.version());
            if let Some(sealed) = self.held.lock().map_err(shown)?.sealed.get(&key) {
                last = Some(sealed.clone());
                continue;
            }
            let mut command = self.world.command("the project declares a kind", Vec::new())?;
            for fact in Carried::declared(self.world.wall, version, declared).map_err(shown)?.facts().map_err(shown)? {
                command = command.action_stating(fact);
            }
            let done = applied(self.writer.apply(command).await, "the project declares a kind")?;
            let sealed = support::declared_by(&self.walls, &self.writer, done.transaction(), &sealer_of(self.writer.wall())).await?;
            let _replaced = self.held.lock().map_err(shown)?.sealed.insert(key, sealed.clone());
            last = Some(sealed);
        }
        last.ok_or_else(|| String::from("the project was given no version to declare"))
    }
}

impl World {
    /// The project's wall, which declares the kinds the wall moves to.
    pub fn mounted(&self) -> Result<&Mounted, String> {
        self.mounted.as_deref().ok_or_else(|| String::from("a project wall moves to no other wall's kinds"))
    }

    /// The command that moves the wall to `version`, carrying `sealed`, the act that declared it, with `standing` for the attributes it
    /// names.
    pub fn carrying_sealed<B: Body>(&self, version: &Version<B>, sealed: Declaring, standing: &[FactDeclaration], reason: &str) -> Result<Command, String> {
        let mut command = self.command(reason, Vec::new())?;
        for fact in Carried::moved(self.project, version, sealed, standing).map_err(shown)?.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The command that moves the wall to `version`: the project declares it with `declared` standing for its attributes, and the wall
    /// carries the act sealed.
    pub async fn moves_by<B: Body + Clone>(&self, version: &Version<B>, declared: &[FactDeclaration], reason: &str) -> Result<Command, String> {
        let sealed = self.mounted()?.declared(std::slice::from_ref(version), declared).await?;
        self.carrying_sealed(version, sealed, declared, reason)
    }

    /// The commands by which the wall moves to the kinds of a unit that holds, owes or both, as a developer's project declares them: the
    /// project declares each chain of versions first, and the wall moves to the last carrying that act sealed.
    pub async fn moves_to_valued_kinds(&self) -> Result<Vec<Command>, String> {
        let standing = self.covers()?;
        let mut moves = Vec::new();
        for sides in [Self::sides(true, true), Self::sides(false, true), Self::sides(true, false)] {
            let chain = self.valued_chain(sides)?;
            let sealed = self.mounted()?.declared(&chain, &standing).await?;
            let last = chain.last().ok_or_else(|| String::from("the chain of versions is never empty"))?;
            moves.push(self.carrying_sealed(last, sealed, &standing, "moves to a kind of a unit that holds value")?);
        }
        Ok(moves)
    }

    /// Apply the bootstrap on `writer`, the first command of the wall; then the move to the node kind when the world has nodes, and the
    /// moves to the kinds of a unit that holds value.
    pub async fn boot(&self, writer: &Writer) -> Result<(), String> {
        ok(writer.apply(self.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
        if self.nodes {
            ok(writer.apply(self.moves_to_node_kind().await?).await, "the wall moves to the node kind")?;
        }
        for moving in self.moves_to_valued_kinds().await? {
            ok(writer.apply(moving).await, "the wall moves to the kind of a unit that holds value")?;
        }
        Ok(())
    }
}

/// A lane of one world with its wall's one writer founded on the system clock, the world's first command applied and then the
/// command that starts its treasury, the unit every value comes from.
pub async fn one(world: &mut World) -> Result<(crate::lane::Lane, Writer), String> {
    let (lane, writer) = crate::lane::founded(world, Clock::System).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.opens_treasury()?).await, "the second command starts the treasury")?;
    Ok((lane, writer))
}

/// What the tests of a world that `mounts` do with it: its move to the node kind and the value they move from its treasury; a trait,
/// not the world's own methods, so a folder whose world does these otherwise keeps its own `moves_to_node_kind`, `path`, `change`
/// and `began`.
pub trait Mounting {
    /// The act that moves the wall to the node kind (`open_node_kind`), which the project declares first.
    ///
    /// # Errors
    /// The kind's, the project's or the command's refusal.
    fn moves_to_node_kind(&self) -> impl std::future::Future<Output = Result<Command, String>>;

    /// A path of `minor` from one unit to another in this world's measure.
    ///
    /// # Errors
    /// The amount's or the path's refusal.
    fn path(&self, minor: i64, from: Uuid, to: Uuid) -> Result<record::path::Move, String>;

    /// A command that moves `minor` into `unit` (a negative number takes it out): one path from the treasury, and nothing else.
    ///
    /// # Errors
    /// The path's or the command's refusal, or a world with no treasury.
    fn change(&self, unit: Uuid, minor: i64) -> Result<Command, String>;

    /// Start a unit on `writer` and give it `minor` (a zero gives nothing): the start, then one path from the treasury, which the
    /// wall must already have. Gives the id the engine issued to the unit.
    fn began(&self, writer: &Writer, sides: record::value::Sides, minor: i64, what: &str) -> impl std::future::Future<Output = Result<Uuid, String>>;
}

impl Mounting for World {
    async fn moves_to_node_kind(&self) -> Result<Command, String> {
        self.moves_by(&self.open_node_kind()?, &self.covers()?, "moves to the node kind").await
    }

    fn path(&self, minor: i64, from: Uuid, to: Uuid) -> Result<record::path::Move, String> {
        record::path::Move::declared(self.measure, Self::amount(minor)?, from, to).map_err(shown)
    }

    fn change(&self, unit: Uuid, minor: i64) -> Result<Command, String> {
        self.command("change", vec![self.path(minor, self.treasury()?, unit)?])
    }

    async fn began(&self, writer: &Writer, sides: record::value::Sides, minor: i64, what: &str) -> Result<Uuid, String> {
        let (command, unit) = self.start(sides)?;
        ok(writer.apply(command).await, what)?;
        if minor != 0 {
            ok(writer.apply(self.change(unit, minor)?).await, what)?;
        }
        Ok(unit)
    }
}

/// Found the project of `world` on `walls`, a wall of its own of the world's attributes, measures and kinds whose founding act declares
/// the agent kind and which declares its measures, and give `world` the act that declared the kind, sealed, and the project's wall
/// (design.md 4.7).
pub async fn mount(walls: &Arc<Walls>, world: &mut World) -> Result<(), String> {
    let mut project = world.project_world();
    let (writer, declared) = found_wall(walls, &mut project, Clock::System).await?;
    ok(writer.apply(project.bootstrap()?).await, "the project declares the world's measures")?;
    world.project = project.wall;
    world.declaring = Some(support::declared_by(walls, &writer, declared, &sealer_of(writer.wall())).await?);
    let attributes = project.covers()?.iter().map(FactDeclaration::attribute).collect();
    let measures = std::iter::once(project.measure).chain(project.also_measured.iter().copied()).collect();
    let held = Held { attributes, measures, sealed: BTreeMap::new() };
    world.mounted = Some(Arc::new(Mounted { walls: Arc::clone(walls), world: project, writer, held: Mutex::new(held) }));
    Ok(())
}
