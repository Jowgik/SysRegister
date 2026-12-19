//! What the four items share: a project wall that declares kind versions, a business wall that moves to them, the attributes the
//! kinds name, one kind of each generic class, the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::{Describes, Stateful};
use crate::common::{Lane, Sealed, World, lane, ok, rows, shown};
use engine::bind::Param;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, UpdateStatement};
use seal::publish::Publication;
use seal::verify::Report;
use sqlx::postgres::PgPoolOptions;
use store::stored::Cell;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use record::start::Start;
use std::collections::BTreeMap;
use store::action::fact::Column as ActionFactColumn;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Startable, Stored, Version};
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
    pub(crate) lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) defines: fixture::ProjectWall,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) names: Names,
    /// The project's sealed acts that declared the kind versions the wall may move to.
    pub(crate) sealed: Sealed,
}

/// The entity kind version an act declared, read back by the one door the engine reads versions by (`Stored::of`).
pub(crate) fn stored_entity(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Version<Entity>, String> {
    match Stored::of(class, name, version, body) {
        Ok(Stored::Entity(kind)) => Ok(kind),
        Ok(other) => Err(format!("a version of another class: {other:?}")),
        Err(failure) => Err(shown(failure)),
    }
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
        Ok(Self { lane, project, pwriter, defines, world, writer, names, sealed: Sealed::new() })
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
        self.carried_moved_by(project, version, self.sealed.of(version)?)
    }

    /// `version` as the wall moves to it, carrying the act `declaring` as the one that declared it.
    pub(crate) fn carried_moved_by<B: Body + Clone>(&self, project: Uuid, version: &Version<B>, declaring: engine::kind_rules::declaring::Declaring) -> Result<Carried, String> {
        engine::kind_rules::carried::Carried::moved(project, version, declaring, &self.covers()?).map_err(shown)
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        carry(&self.world, &self.carried_moved(self.pwriter.wall(), version)?)
    }

    /// The project declares `version`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.carried_declared(&version)?)?, &version, "the project declares a kind").await?;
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

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// The kind versions the acts of `writer` carried, read from the sealed action facts.
    pub(crate) async fn carried_by(&self, writer: &Writer) -> Result<Vec<Carried>, String> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
        for fact in facts.iter().filter(|fact| Carried::owns(fact.fact().attribute())) {
            match by_action.get_mut(&fact.action()) {
                Some(held) => {
                    let _before = held.insert(fact.fact().attribute(), fact.fact().value().clone());
                }
                None => {
                    let _none_before = by_action.insert(fact.action(), BTreeMap::from([(fact.fact().attribute(), fact.fact().value().clone())]));
                }
            }
        }
        let standing = crate::common::standing_terms(&self.lane, writer).await?;
        let mut found = Vec::new();
        for held in by_action.values() {
            found.push(crate::common::carried_from(held, &standing)?);
        }
        Ok(found)
    }

    /// Every action fact row of `writer`'s wall, printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, String> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }
}

/// A unit of a kind that marks one of its facts sensitive states that fact; what the store holds of it, as bytes.
pub(crate) async fn sensitive_as_stored(scene: &Scene) -> Result<Vec<u8>, String> {
    let marked = Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(scene.names.account, Sensitivity::Sensitive)).map_err(shown)?;
    let version = scene.hold("private", marked).await?;
    for (attribute, mark) in [(scene.names.state, Sensitivity::NotSensitive), (scene.names.account, Sensitivity::Sensitive)] {
        if version.body().mark(attribute) != Some(mark) {
            return Err(String::from("the kind lost a mark"));
        }
    }
    let stated = started(&version)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "secret name")?);
    ok(scene.writer.apply(scene.starts(&stated)?).await, "a unit states a sensitive fact")?;
    let facts: Vec<record::fact::FactRow<Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
    facts.iter().find(|row| row.unit() == stated.unit() && row.attribute() == scene.names.account).map(|row| row.value().encode()).ok_or_else(|| String::from("no fact row"))
}

impl Scene {
    /// The findings of the seal's verification of `writer`'s wall.
    pub(crate) async fn findings(&self, writer: &Writer) -> Result<usize, String> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?.findings().len())
    }

    /// The report of the seal's verification of `writer`'s wall, whole.
    pub(crate) async fn report(&self, writer: &Writer) -> Result<Report<engine::refusal::Refusal>, String> {
        self.lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)
    }

    /// Runs `statement`, an update built around the engine (the engine has none), and returns the rows it touched.
    pub(crate) async fn around(&self, statement: &UpdateStatement) -> Result<u64, String> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await.map_err(shown)?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        pool.close().await;
        Ok(done.rows_affected())
    }

    /// Changes the value every action fact of `attribute` holds in `writer`'s wall, around the engine; the rows touched.
    pub(crate) async fn forge_act_fact(&self, writer: &Writer, attribute: Uuid) -> Result<u64, String> {
        let mut update = Query::update();
        let statement = update
            .table(ActionFactColumn::Table)
            .value(ActionFactColumn::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
            .and_where(Expr::col(ActionFactColumn::Wall).eq(Expr::val(Cell::Id(writer.wall()).value())))
            .and_where(Expr::col(ActionFactColumn::Attribute).eq(Expr::val(Cell::Id(attribute).value())));
        self.around(statement).await
    }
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
