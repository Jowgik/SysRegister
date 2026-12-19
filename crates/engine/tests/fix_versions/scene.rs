//! What the four items share: a project wall that declares kind versions, a business wall that moves to them, the attributes the
//! kinds name, one kind of each generic class, the starts of units under them, and the read-back of the rows a check looks at.

use crate::common::{Lane, Sealed, World, lane, ok, shown};
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use unit::shelf::{Body, Shelf, Startable, Version};
pub(crate) use fixture::carry::carry;

/// The name of the membership kind.
pub(crate) const GROUP: &str = "group";

/// The attributes of the kinds the checks declare.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) state: Uuid,
    pub(crate) price: Uuid,
    pub(crate) asking: Uuid,
    pub(crate) stray: Uuid,
    pub(crate) account: Uuid,
    pub(crate) node_state: Uuid,
}

impl Names {
    pub(crate) fn new() -> Self {
        Self { state: base::id::issue(), price: base::id::issue(), asking: base::id::issue(), stray: base::id::issue(), account: base::id::issue(), node_state: base::id::issue() }
    }
}

/// A project wall and a business wall on one database.
#[derive(Debug)]
pub(crate) struct Scene {
    /// The pool the writers of the scene draw on, held for as long as the scene lives.
    pub(crate) _lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) defines: fixture::ProjectWall,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) names: Names,
    /// The project's sealed acts that declared the kind versions the wall may move to.
    pub(crate) sealed: Sealed,
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, String> {
        let lane = lane().await?;
        let names = Names::new();
        let mut projected = World::generic();
        projected.attribute = names.state;
        projected.founded_with = Self::project_facts(&names)?;
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let mut world = World::generic();
        world.attribute = names.state;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        Ok(Self { _lane: lane, project, pwriter, defines, world, writer, names, sealed: Sealed::new() })
    }

    /// The command that declares every attribute the kinds name.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, String> {
        self.named(self.world.bootstrap()?)
    }

    /// `declaring` with every attribute the kinds name declared.
    fn named(&self, declaring: DeclaringCommand) -> Result<DeclaringCommand, String> {
        let mut declaring = declaring;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name besides the wall's state, each with its limits: the one list the business wall's setup and the
    /// project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        let words = World::any_text();
        let numbers = StatedLimits::number(0, 1_000_000);
        let mut facts = Vec::new();
        for attribute in [names.account, names.node_state] {
            facts.push(FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown)?);
        }
        for attribute in [names.price, names.asking, names.stray] {
            facts.push(FactDeclaration::parse(&attribute.to_string(), &numbers).map_err(shown)?);
        }
        Ok(facts)
    }

    /// What the project wall's founding declares beside the state, which its agent kind declares by the world's attribute: every
    /// attribute the kinds name, so the declaration door (JG056) admits each kind it carries, with no act after the founding.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        Self::facts(names)
    }

    /// A project and a business wall: the business wall declares every attribute the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, String> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes")?;
        Ok(scene)
    }

    /// The proof that declarations stand for the state and every attribute the kinds of this scene name.
    fn covers(&self) -> Result<Vec<engine::declaration::fact::FactDeclaration>, String> {
        let words = World::any_text();
        let names = &self.names;
        let mut all = Vec::new();
        for attribute in [names.state, names.account, names.node_state, names.price, names.asking, names.stray] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown)?);
        }
        Ok(all)
    }

    /// `version` as the project declares it, made from the proof of the declarations.
    pub(crate) fn carried_declared<B: Body + Clone>(&self, version: &Version<B>) -> Result<Carried, String> {
        self.defines.defines(version, &self.covers()?).map_err(shown)
    }

    /// `version` as the wall moves to it, made from the proof of the declarations.
    pub(crate) fn carried_moved<B: Body + Clone>(&self, project: Uuid, version: &Version<B>) -> Result<Carried, String> {
        engine::kind_rules::carried::Carried::moved(project, version, self.sealed.of(version)?, &self.covers()?).map_err(shown)
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        carry(&self.world, &self.carried_moved(self.pwriter.wall(), version)?)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        self.sealed.declared(&self._lane.walls, &self.pwriter, carry(&self.project, &self.carried_declared(version)?)?, version, "the project declares a kind version").await
    }

    /// The project declares `version`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        self.declare(&version).await?;
        self.take(&version).await?;
        Ok(version)
    }

    /// The wall moves to `version`, which the project need not have declared in this scene.
    pub(crate) async fn take<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        ok(self.writer.apply(carry(&self.world, &self.carried_moved(self.pwriter.wall(), version)?)?).await, "the wall moves to a kind")
    }

    /// The command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, String> {
        self.world.starts(starting)
    }

}

impl Scene {

}

impl Scene {
    /// The command that moves `unit` to the state `state`.
    pub(crate) fn stepping(&self, unit: Uuid, state: &str) -> Result<Command, String> {
        Ok(self.world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(text(self.names.state, state)?)))
    }
}

/// A start of a unit of `version`, a kind version in force: its kind, its version and its two sides are the version's, stating nothing yet.
pub(crate) fn started<B: Startable>(version: &Version<B>) -> Result<Starting, String> {
    Starting::of_version(version).map_err(shown)
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(held).map_err(shown)?, Stance::Assert))
}
