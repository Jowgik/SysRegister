//! What the act tests share beside the fixture (founder-rulings.md#the-test): the world of the act tests, whose agent kind states
//! `AGENT_STATE` and describes the world's attribute, the node kind a test begins nodes under, and the queue of starts. Tests use
//! no assert macro (clippy.toml): each returns `Result<(), String>`. The database is the one `DATABASE_URL` names; each test makes
//! a database of its own on it.

use base::id::Uuid;
use engine::command::{Command, Declare};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::writer::Writer;
pub(crate) use fixture::lane::{Founded, Lane, act_node, connect, count, found, grant_node, lane, lane_of, lane_under, not_granted, outside_count, rows};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run, shown};
pub(crate) use fixture::world::{AGENT_STATE, World};
pub(crate) use support::project::sealer_of;

/// The name of the kind of the nodes a test begins.
pub(crate) const NODE: &str = "node";

/// What the world of the act tests holds beside the fixture's.
pub(crate) trait ActWorld: Sized {
    /// A world whose agent kind states `AGENT_STATE` and describes the world's attribute.
    fn new() -> Self;

    /// The version of the node kind a test begins nodes under: "open", holding members that are "open" nodes or "active" units, with
    /// no rule on counts; it describes its state and `described`, each not sensitive, and nothing else.
    fn node_kind(&self, described: &[Uuid]) -> Result<unit::shelf::Version<unit::membership::Membership>, String>;

    /// The act that moves the wall to the node kind version `version`, which describes `described` beside its state, carrying the
    /// project's sealed act that declared it (`support::declared_by`).
    fn moves_to_node_kind(&self, version: &unit::shelf::Version<unit::membership::Membership>, declaring: engine::kind_rules::declaring::Declaring, described: &[Uuid]) -> Result<Command, String>;
}

impl ActWorld for World {
    fn new() -> Self {
        Self::describing()
    }

    fn node_kind(&self, described: &[Uuid]) -> Result<unit::shelf::Version<unit::membership::Membership>, String> {
        let mut stating = unit::membership::Membership::stating(AGENT_STATE, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["open", "active"], unit::membership::Direction::Flat)
            .and_then(|stating| stating.rule("open", "open", unit::membership::Count::any(), unit::membership::Count::any()))
            .and_then(|stating| stating.rule("open", "active", unit::membership::Count::any(), unit::membership::Count::any()))
            .map_err(shown)?;
        for each in described {
            stating = stating.fact(*each, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        let body = stating.declared().map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::membership::Membership>::of(self.project).declared(NODE, body).map_err(shown)?.1)
    }

    fn moves_to_node_kind(&self, version: &unit::shelf::Version<unit::membership::Membership>, declaring: engine::kind_rules::declaring::Declaring, described: &[Uuid]) -> Result<Command, String> {
        let mut command = self.command("moves to the node kind", Vec::new())?;
        let mut declared = Vec::new();
        for attribute in std::iter::once(&AGENT_STATE).chain(described) {
            declared.push(FactDeclaration::parse(&attribute.to_string(), &Self::any_text()).map_err(shown)?);
        }
        let carried = Carried::moved(self.project, version, declaring, &declared).map_err(shown)?;
        for fact in carried.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }
}

/// What a founded wall of the act tests does beside the fixture's.
pub(crate) trait ActFounded {
    /// The project declares the attributes the node kind names and then the node kind, describing `described`, in acts of its own, and
    /// the wall moves to it carrying the act that declared it, sealed.
    async fn moves_to_node_kind(&self, lane: &Lane, declarations: &[FactDeclaration], described: &[Uuid]) -> Result<(), String>;
}

impl ActFounded for Founded {
    async fn moves_to_node_kind(&self, lane: &Lane, declarations: &[FactDeclaration], described: &[Uuid]) -> Result<(), String> {
        let project = self.project.as_deref().ok_or_else(|| String::from("the wall is a project: it moves to no other wall's kinds"))?;
        let version = project.world.node_kind(described)?;
        let mut declaring = project.world.bootstrap()?;
        for declaration in declarations {
            declaring = declaring.declaring(Declare::Fact(declaration.clone()));
        }
        ok(project.writer.apply(declaring).await, "the project declares the attributes of the node kind")?;
        let mut command = project.world.command("declares the node kind", Vec::new())?;
        let mut covering = vec![FactDeclaration::parse(&AGENT_STATE.to_string(), &World::any_text()).map_err(shown)?];
        covering.extend(declarations.iter().cloned());
        for fact in Carried::declared(project.world.wall, &version, &covering).map_err(shown)?.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        let done = applied(project.writer.apply(command).await, "the project declares the node kind")?;
        let sealed = support::declared_by(&lane.walls, &project.writer, done.transaction(), &sealer_of(project.writer.wall())).await?;
        ok(self.writer.apply(self.world.moves_to_node_kind(&version, sealed, described)?).await, "the wall moves to the node kind")
    }
}

/// The commands of `sizes` starts (`starts_of`), sent without waiting (`sent`), and the transaction of each once it is applied.
pub(crate) async fn queued(world: &World, writer: &Writer, sizes: &[usize]) -> Result<Vec<Uuid>, String> {
    let (commands, _units) = crate::split::starts_of(world, sizes)?;
    let mut made = Vec::with_capacity(commands.len());
    for got in crate::split::sent(writer, commands).await? {
        made.push(applied(got, "a queued start")?.transaction());
    }
    Ok(made)
}
