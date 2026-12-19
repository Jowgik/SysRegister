//! What the checks share: a project wall that declares kind versions, a business wall that moves to them, the attributes the kinds name
//! and the ones they do not, the three kinds the checks use (an operation kind and a transaction kind that describe facts, an entity
//! kind for the unit an act starts) and the acts that state facts.

use std::sync::Arc;
use unit::records::Stateful;
use crate::common::{Lane, Sealed, World, lane, ok, rows, shown};
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::command::{ActFact, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use record::start::Start;
use unit::access::Access;
use unit::operations::{Operation, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
use unit::transactions::{Effect, Transaction};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The operation kind whose actions state a note.
pub(crate) const REGISTER: &str = "register";
/// The transaction kind whose transactions state a stamp.
pub(crate) const PLAIN: &str = "plain";
/// The entity kind of the unit an act starts.
pub(crate) const TAG: &str = "tag";

/// The attributes of the kinds the checks declare. `ghost` is declared by no wall.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) state: Uuid,
    pub(crate) label: Uuid,
    pub(crate) note: Uuid,
    pub(crate) stamp: Uuid,
    pub(crate) stray: Uuid,
    pub(crate) ghost: Uuid,
}

impl Names {
    pub(crate) fn new() -> Self {
        Self { state: base::id::issue(), label: base::id::issue(), note: base::id::issue(), stamp: base::id::issue(), stray: base::id::issue(), ghost: base::id::issue() }
    }
}

/// A project wall and a business wall on one database.
#[derive(Debug)]
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) names: Names,
    /// The project's sealed acts that declared the kind versions the wall may move to.
    pub(crate) sealed: Sealed,
}

/// The kind of the unit an act starts: a state and a label.
pub(crate) fn tag(names: &Names) -> Result<Entity, String> {
    Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|entity| entity.with(names.label, Sensitivity::NotSensitive)).map_err(shown)
}

/// An operation kind that starts a unit of the tag kind, its label the argument of `name`, and describes the facts of `attributes`.
/// Its step names the unit, its kind and the fact it states (call binding): the writer makes the start from it.
pub(crate) fn registering(names: &Names, attributes: &[(Uuid, Sensitivity)]) -> Result<Operation, String> {
    let steps = vec![Bound::start("tag", TAG, &[(names.label, "name")]).map_err(shown)?];
    Operation::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, attributes).map_err(shown)
}

/// A transaction kind that allows a fact and a value and describes the facts of `attributes`.
pub(crate) fn plain(attributes: &[(Uuid, Sensitivity)]) -> Result<Transaction, String> {
    Transaction::allowing(&[Effect::Value, Effect::Fact], attributes).map_err(shown)
}

/// A fact of a text, asked of an act.
pub(crate) fn said(attribute: Uuid, held: &str) -> Result<ActFact, String> {
    Ok(ActFact::new(attribute, FactValue::text(held).map_err(shown)?))
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, String> {
        Self::bare_named(Names::new()).await
    }

    /// As `bare`, the attributes the kinds name being `names`: the project's founding declares exactly these.
    pub(crate) async fn bare_named(names: Names) -> Result<Self, String> {
        Self::founded_on(lane().await?, names).await
    }

    /// A product of its own and a consumer wall of it, founded on this scene's database and under its attributes: the second product
    /// shares no kind definition with this one (a product's consumers all hold the product's version, so two walls on two versions of
    /// a kind are two products, founder-rulings.md, 2026-11-27).
    pub(crate) async fn beside(&self) -> Result<Self, String> {
        let lane = Lane { walls: Arc::clone(&self.lane.walls), keys: Arc::clone(&self.lane.keys), url: self.lane.url.clone() };
        Self::founded_on(lane, self.names.clone()).await
    }

    async fn founded_on(lane: Lane, names: Names) -> Result<Self, String> {
        // The project is founded as a project, so its founding act declares the agent kind every wall of it moves to, and a kind
        // declared on it is declared by the wall that is the project (design.md 4.7; row 44's gate refuses a declaration by any other
        // wall). The business wall below is founded under it, as gate7_kinds' scene founds its pair.
        let mut project = World::generic();
        project.projecting = true;
        // The agent kind states its state by the world's attribute, so the project's agent kind is the wall's only when both name the
        // same attribute: the version the wall moves to is the version the project's declaring act states (`Carried::traced`).
        project.attribute = names.state;
        project.founded_with = Self::project_facts(&names)?;
        let (pwriter, declared) = fixture::lane::found_wall(&lane.walls, &mut project, Clock::System).await?;
        let project_declaring = support::declared_by(&lane.walls, &pwriter, declared, &support::project::sealer_of(pwriter.wall())).await?;
        let mut world = World::generic();
        world.attribute = names.state;
        world.project = project.wall;
        world.declaring = Some(project_declaring);
        let writer = lane.found(&mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, world, writer, names, sealed: Sealed::new() })
    }

    /// The command that declares every attribute the kinds name, and `stray`: declared by the wall, described by no kind.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, String> {
        let mut declaring = self.world.bootstrap()?;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name, and `stray`, besides the wall's state, each with its limits: the one list the business wall's
    /// setup and the project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        [names.label, names.note, names.stamp, names.stray].iter().map(|attribute| FactDeclaration::parse(&attribute.to_string(), &World::any_text()).map_err(shown)).collect()
    }

    /// What the project wall's founding declares beside the state: every attribute the kinds name, so the declaration door (JG056)
    /// admits each kind it carries, with no act after the founding. The state is declared by the founding itself, the agent kind
    /// stating its state by it, so it is not declared a second time here.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        Self::facts(names)
    }

    /// A project and a business wall: the business wall declares every attribute the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, String> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes")?;
        Ok(scene)
    }

    /// A scene whose wall holds the tag kind, the register kind describing `noted`, and the plain kind describing `stamped`.
    pub(crate) async fn holding(noted: &[(Uuid, Sensitivity)], stamped: &[(Uuid, Sensitivity)]) -> Result<Self, String> {
        let scene = Self::new().await?;
        let _tag = scene.hold(TAG, tag(&scene.names)?).await?;
        let _register = scene.hold(REGISTER, registering(&scene.names, noted)?).await?;
        let _plain = scene.hold(PLAIN, plain(stamped)?).await?;
        Ok(scene)
    }

    /// The usual scene: register describes the note, plain describes the stamp.
    pub(crate) async fn usual() -> Result<Self, String> {
        let scene = Self::new().await?;
        let (note, stamp) = (scene.names.note, scene.names.stamp);
        let _tag = scene.hold(TAG, tag(&scene.names)?).await?;
        let _register = scene.hold(REGISTER, registering(&scene.names, &[(note, Sensitivity::NotSensitive)])?).await?;
        let _plain = scene.hold(PLAIN, plain(&[(stamp, Sensitivity::Sensitive)])?).await?;
        Ok(scene)
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?).map_err(shown)?)
    }

    /// The proof that declarations stand for every attribute the kinds of this scene name (`ghost` is declared by no wall).
    pub(crate) fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        let words = World::any_text();
        let names = &self.names;
        let mut all = Vec::new();
        for attribute in [names.state, names.label, names.note, names.stamp, names.stray] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown)?);
        }
        Ok(all)
    }

    /// The project declares `version` 1 of `name`, then the wall moves to it.
    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &Carried::declared(self.pwriter.wall(), version, &self.covers()?).map_err(shown)?)?, version, "the project declares a kind").await
    }

    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &Carried::declared(self.pwriter.wall(), &version, &self.covers()?).map_err(shown)?)?, &version, "the project declares a kind").await?;
        ok(self.writer.apply(self.moving(&version)?).await, "the wall moves to a kind")?;
        Ok(version)
    }

    /// A start of a unit of the tag kind, in its first state, with a label.
    pub(crate) fn opened(&self, label: &str) -> Result<Starting, String> {
        let kind = self.version_of(TAG, tag(&self.names)?)?;
        Ok(Starting::of_version(&kind).map_err(shown)?.stating(text(self.names.state, "open")?).stating(text(self.names.label, label)?))
    }

    /// The command that calls the register kind at version 1, which starts one unit labelled `label`: the action states no fact yet.
    /// A call hands only its arguments; the writer makes the start from the kind's step.
    pub(crate) fn registers(&self, label: &str) -> Result<Command, String> {
        self.world.command("registers", Vec::new())?.calling(REGISTER, 1, Primitive::Start, &[("name", FactValue::text(label).map_err(shown)?)]).map_err(shown)
    }

    /// The command that starts one unit with no call: it states no action fact and names no transaction kind yet.
    pub(crate) fn starts(&self, label: &str) -> Result<Command, String> {
        Ok(self.world.command("starts", Vec::new())?.starting(self.opened(label)?))
    }

    /// The units the wall started, read back.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// How many action facts and how many transaction facts of `attribute` the wall holds, read back.
    pub(crate) async fn facts_of(&self, attribute: Uuid) -> Result<(usize, usize), String> {
        let (action, transaction) = self.fact_rows(&self.writer).await?;
        let named = attribute.to_string();
        Ok((action.iter().filter(|row| row.contains(&named)).count(), transaction.iter().filter(|row| row.contains(&named)).count()))
    }

    /// Every action fact row and every transaction fact row of `writer`'s wall printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<(Vec<String>, Vec<String>), String> {
        let action: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, store::action::fact::Column::Table).await?;
        let transaction: Vec<transaction::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, store::transaction::fact::Column::Table).await?;
        let (mut first, mut second): (Vec<String>, Vec<String>) = (action.iter().map(|row| format!("{row:?}")).collect(), transaction.iter().map(|row| format!("{row:?}")).collect());
        first.sort();
        second.sort();
        Ok((first, second))
    }
}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, String> {
    times.sort_unstable();
    let place = times.len().saturating_mul(99).checked_div(100).ok_or_else(|| String::from("no time"))?;
    times.get(place).copied().ok_or_else(|| String::from("no times were taken"))
}

impl Scene {
    /// The findings of the seal's verification of the business wall.
    pub(crate) async fn findings(&self) -> Result<usize, String> {
        Ok(self.lane.walls.verify(&self.writer, &seal::publish::Publication::Nothing).await.map_err(shown)?.findings().len())
    }

    /// Changes the value every transaction fact of `attribute` holds in the wall, around the engine (the engine has no such update); the rows touched.
    pub(crate) async fn forge_transaction_fact(&self, attribute: Uuid) -> Result<u64, String> {
        use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
        use store::stored::Cell;
        use store::transaction::fact::Column;
        let mut update = Query::update();
        let statement = update
            .table(Column::Table)
            .value(Column::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
            .and_where(Expr::col(Column::Wall).eq(Expr::val(Cell::Id(self.writer.wall()).value())))
            .and_where(Expr::col(Column::Attribute).eq(Expr::val(Cell::Id(attribute).value())));
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await.map_err(shown)?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        pool.close().await;
        Ok(done.rows_affected())
    }
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(held).map_err(shown)?, Stance::Assert))
}

impl Project for Scene {
    fn project(&self) -> Uuid {
        self.pwriter.wall()
    }
}
