//! What the four items share: a project wall that declares kind versions, a business wall that moves to them, the attributes the
//! kinds name, one kind of each generic class, the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::Stateful;
use crate::common::{Lane, World, applied, lane, ok, rows, shown};
use engine::bind::Param;
use sea_query::{PostgresQueryBuilder, UpdateStatement};
use sqlx::postgres::PgPoolOptions;
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use store::action::fact::Column as ActionFactColumn;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Operation, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
use unit::transactions::{Effect, Transaction};
pub(crate) use fixture::shared::{number};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The name of the entity kind every check starts units under.
pub(crate) const LISTING: &str = "listing";
/// The name of the agent kind of a developer's account.
pub(crate) const ACCOUNT: &str = "account";
/// The name of the membership kind.
pub(crate) const GROUP: &str = "group";
/// The name of the operation kind, whose time guard is far ahead.
pub(crate) const CALL: &str = "call";
/// The name of the transaction kind.
pub(crate) const PLAIN: &str = "plain";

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
    /// The proof that declarations stand for every attribute the checks' kinds name, the ones the scene declares.
    pub(crate) fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        let words = World::any_text();
        let declarations: Vec<FactDeclaration> = [self.state, self.price, self.asking, self.stray, self.account, self.node_state]
            .iter()
            .map(|attribute| FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown))
            .collect::<Result<_, _>>()?;
        Ok(declarations)
    }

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
}

/// The kind of a listing: it states a price and an asking, the price must be below the asking, and it moves from open to sold.
pub(crate) fn listing(names: &Names) -> Result<Entity, String> {
    let below = Guard::declared(
        Operand::Fact { holder: Holder::Unit, attribute: names.price, fact_type: FactType::Number },
        Operator::LessThan,
        Operand::Fact { holder: Holder::Unit, attribute: names.asking, fact_type: FactType::Number },
    )
    .map_err(shown)?;
    Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "sold"))
        .and_then(|entity| entity.with(names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.asking, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(below))
        .map_err(shown)
}

/// The kind of an account: an agent that states a name, and a state.
pub(crate) fn account(names: &Names) -> Result<Agent, String> {
    Agent::new(names.state, "active", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|agent| agent.with(names.account, Sensitivity::NotSensitive)).map_err(shown)
}

/// The kind of a group: a node in the state open, of members in the state active, any count on both sides.
pub(crate) fn group(names: &Names) -> Result<Membership, String> {
    Membership::stating(names.node_state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)
}

/// The kind of an operation that starts a unit and places it in a node, guarded: the act's time is before `before`.
pub(crate) fn guarded(names: &Names, before: i64) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", ACCOUNT, &[(names.state, "name")]).map_err(shown)?, Bound::join(GROUP, "unit", &[], &[(names.node_state, "opened")]).map_err(shown)?];
    let guard = Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    Operation::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text)), ("opened", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &[]).map_err(shown)?.timed(guard).map_err(shown)
}

/// The kind of a transaction that may change facts, move value and change memberships.
pub(crate) fn plain() -> Result<Transaction, String> {
    Transaction::allowing(&[Effect::Value, Effect::Fact, Effect::Membership], &[]).map_err(shown)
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
        Ok(Self { lane, project, pwriter, defines, world, writer, names })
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

    /// The command by which the wall moves to `version`: the project declares it first, and the move carries the project's sealed
    /// declaring act (`support::declared_by`).
    pub(crate) async fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        let declared = self.defines.defines(version, &self.names.standing_declarations()?).map_err(shown)?;
        let act = applied(self.pwriter.apply(carry(&self.project, &declared)?).await, "the project declares a kind")?.transaction();
        let sealed = support::declared_by(&self.lane.walls, &self.pwriter, act, &crate::common::sealer_of(self.pwriter.wall())).await?;
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, sealed, &self.names.standing_declarations()?).map_err(shown)?)
    }

    /// The project declares `version`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        ok(self.writer.apply(self.moving(&version).await?).await, "the wall moves to a kind")?;
        Ok(version)
    }

    /// One kind of each class, declared in the project and taken by the wall.
    pub(crate) async fn five(&self) -> Result<(), String> {
        let _entity = self.hold(LISTING, listing(&self.names)?).await?;
        let _agent = self.hold(ACCOUNT, account(&self.names)?).await?;
        let _membership = self.hold(GROUP, group(&self.names)?).await?;
        let _operation = self.hold(CALL, guarded(&self.names, 4_102_444_800_000_000)?).await?;
        let _transaction = self.hold(PLAIN, plain()?).await?;
        Ok(())
    }

    /// A listing start that states what its kind asks of a first listing: the first state, a price below the asking.
    pub(crate) fn listed(&self, price: i64, asking: i64) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.version_of(LISTING, listing(&self.names)?)?).map_err(shown)?.stating(text(self.names.state, "open")?).stating(number(self.names.price, price)).stating(number(self.names.asking, asking)))
    }

    /// The command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, String> {
        self.world.starts(starting)
    }

    /// Every action fact row of `writer`'s wall, printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, String> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }
}

impl Scene {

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

}

impl Scene {
    /// The command that moves `unit` to the state `state`.
    pub(crate) fn stepping(&self, unit: Uuid, state: &str) -> Result<Command, String> {
        Ok(self.world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(text(self.names.state, state)?)))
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
