//! What the four items share: a project wall that declares kind versions, a business wall that moves to them, the attributes the
//! kinds name, one kind of each generic class, the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::{Describes, Stateful};
use crate::common::{Lane, Sealed, World, lane, ok, rows};
use engine::bind::Param;
use engine::sealing::{BlockColumn, BlockRow};
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, UpdateStatement};
use seal::publish::Publication;
use seal::verify::Report;
use sqlx::postgres::PgPoolOptions;
use store::stored::Cell;
use support::failure::Failure;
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
use record::start::Start;
use std::collections::BTreeMap;
use store::action::fact::Column as ActionFactColumn;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Operation, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Startable, Version};
use unit::transactions::{Effect, Transaction};
use fixture::lane::found_wall;
use fixture::world::Automated;
use support::project::sealer_of;
pub(crate) use fixture::shared::{number};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The name of the entity kind every check starts units under.
pub(crate) const LISTING: &str = "listing";
/// The name of the agent kind of a developer's account: the founding's generic agent kind, which the business wall moves to at
/// its founding, so the scene declares no second version of the agent class.
pub(crate) const ACCOUNT: &str = fixture::world::AGENT;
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
    pub(crate) fn new() -> Self {
        Self { state: base::id::issue(), price: base::id::issue(), asking: base::id::issue(), stray: base::id::issue(), account: base::id::issue(), node_state: base::id::issue() }
    }
}

/// The five kinds of one wall, each at version 1.
#[derive(Debug, Clone)]
pub(crate) struct Five {
    pub(crate) entity: Version<Entity>,
    pub(crate) agent: Version<Agent>,
    pub(crate) membership: Version<Membership>,
    pub(crate) operation: Version<Operation>,
    pub(crate) transaction: Version<Transaction>,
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

/// The kind of a listing: it states a price and an asking, the price must be below the asking, and it moves from open to sold.
pub(crate) fn listing(names: &Names) -> Result<Entity, Failure> {
    let below = Guard::declared(
        Operand::Fact { holder: Holder::Unit, attribute: names.price, fact_type: FactType::Number },
        Operator::LessThan,
        Operand::Fact { holder: Holder::Unit, attribute: names.asking, fact_type: FactType::Number },
    )?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "sold"))
        .and_then(|entity| entity.with(names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.asking, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(below))?)
}

/// The kind of an account: an agent that states a name, and a state.
pub(crate) fn account(names: &Names) -> Result<Agent, Failure> {
    Ok(Agent::new(names.state, "active", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|agent| agent.with(names.account, Sensitivity::NotSensitive))?)
}

/// The kind of a group: a node in the state open, of members in the state active, any count on both sides.
pub(crate) fn group(names: &Names) -> Result<Membership, Failure> {
    Ok(Membership::stating(names.node_state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)?)
}

/// The kind of an operation that starts an agent and begins a group with it as its first member, the group in the state its
/// parameter `node` names, guarded: the act's time is before `before`. Its steps name every part they make (call binding).
pub(crate) fn guarded(names: &Names, before: i64) -> Result<Operation, Failure> {
    let steps = vec![
        Bound::start("member", crate::common::AGENT, &[])?,
        Bound::join(GROUP, "member", &[], &[(names.node_state, "node")])?,
    ];
    let guard = Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact)?))?;
    Ok(Operation::declared(&[("node", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &[])?.timed(guard)?)
}

/// The kind of a transaction that may change facts, move value and change memberships.
pub(crate) fn plain() -> Result<Transaction, Failure> {
    Ok(Transaction::allowing(&[Effect::Value, Effect::Fact, Effect::Membership], &[])?)
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here). The project declares
    /// every attribute the kinds name, so that each kind it carries is made from a proof of those declarations.
    pub(crate) async fn bare() -> Result<Self, Failure> {
        let lane = lane().await?;
        let names = Names::new();
        // The project is a wall of definitions: it declares its agent kind itself, so `projecting` makes its founding act a
        // declaration naming its own wall, not a move to another project's kind. Its one agent kind describes the account
        // attribute, so `ACCOUNT` is that founding version and the scene declares no second version of the agent class.
        let mut project = World::generic();
        project.attribute = names.state;
        project.described = vec![(names.account, World::any_text())];
        project.projecting = true;
        let (pwriter, founding) = found_wall(&lane.walls, &mut project, Clock::System).await?;
        // The business wall takes the project's agent kind through the project's sealed declaring act, so it belongs to this project.
        let declaring = support::declared_by(&lane.walls, &pwriter, founding, &sealer_of(pwriter.wall())).await?;
        let mut after = project.declaring("declares what its kinds name")?;
        for declaration in Self::declarations(&names)?.into_iter().filter(|declaration| declaration.attribute() != names.state && declaration.attribute() != names.account) {
            after = after.declaring(Declare::Fact(declaration));
        }
        ok(pwriter.apply(after).await, "the project declares the attributes its kinds name")?;
        // The business wall holds its automation agent (founder, 2026-11-19: "the wall's automation agent, granted at founding"), so a
        // caused trigger kind, scheduled or reacting, is declared on it as its design asks; a wall that started none refuses one.
        let mut world = World::generic().automated(Automated::Granting(Vec::new()));
        world.attribute = names.state;
        world.described = vec![(names.account, World::any_text())];
        world.project = project.wall;
        world.declaring = Some(declaring);
        let writer = lane.found(&mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, world, writer, names, sealed: Sealed::new() })
    }

    /// The declaration of every attribute the kinds name, the state among them: what a project and a wall each declare.
    fn declarations(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
        let words = World::any_text();
        let numbers = StatedLimits::number(0, 1_000_000);
        let mut all = Vec::new();
        for attribute in [names.state, names.account, names.node_state] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &words)?);
        }
        for attribute in [names.price, names.asking, names.stray] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &numbers)?);
        }
        Ok(all)
    }

    /// The proof that declarations stand for every attribute the kinds of this scene name.
    fn covers(&self) -> Result<Vec<FactDeclaration>, Failure> {
        Self::declarations(&self.names)
    }

    /// `version` as the project carries it when it declares it: made from the proof of the declarations.
    pub(crate) fn declared<B: Body + Clone>(&self, version: &Version<B>) -> Result<Carried, Failure> {
        Ok(Carried::declared(self.pwriter.wall(), version, &self.covers()?)?)
    }

    /// `version` as the wall carries it when it moves to it: made from the proof of the declarations.
    pub(crate) fn moved<B: Body + Clone>(&self, version: &Version<B>) -> Result<Carried, Failure> {
        Ok(Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?)?)
    }

    /// The command that declares every attribute the kinds name.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, Failure> {
        let mut declaring = self.world.bootstrap()?;
        for declaration in Self::declarations(&self.names)?.into_iter().filter(|declaration| declaration.attribute() != self.names.state && declaration.attribute() != self.names.account) {
            declaring = declaring.declaring(Declare::Fact(declaration));
        }
        Ok(declaring)
    }

    /// A project and a business wall: the business wall declares every attribute the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, Failure> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes")?;
        Ok(scene)
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, Failure> {
        carry(&self.world, &self.moved(version)?)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), Failure> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.declared(version)?)?, version, "the project declares a kind").await
    }

    /// The project declares `version`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, Failure> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body)?;
        self.declare(&version).await?;
        self.take(&version).await?;
        Ok(version)
    }

    /// The wall moves to `version`, which the project need not have declared in this scene.
    pub(crate) async fn take<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), Failure> {
        ok(self.writer.apply(carry(&self.world, &self.moved(version)?)?).await, "the wall moves to a kind")
    }

    /// One kind of each class, declared in the project and taken by the wall. The agent class is the founding's agent kind, which the
    /// business wall already took at its founding, so no second version of that class is declared.
    pub(crate) async fn five(&self) -> Result<Five, Failure> {
        Ok(Five {
            entity: self.hold(LISTING, listing(&self.names)?).await?,
            agent: self.version_of(ACCOUNT, account(&self.names)?)?,
            membership: self.hold(GROUP, group(&self.names)?).await?,
            operation: self.hold(CALL, guarded(&self.names, 4_102_444_800_000_000)?).await?,
            transaction: self.hold(PLAIN, plain()?).await?,
        })
    }

    /// A listing start that states what its kind asks of a first listing: the first state, a price below the asking.
    pub(crate) fn listed(&self, price: i64, asking: i64) -> Result<Starting, Failure> {
        Ok(started(&self.listing_one()?)?.stating(text(self.names.state, "open")?).stating(number(self.names.price, price)).stating(number(self.names.asking, asking)))
    }

    /// Version 1 of the listing kind, as `five` holds it.
    pub(crate) fn listing_one(&self) -> Result<Version<Entity>, Failure> {
        self.version_of(LISTING, listing(&self.names)?)
    }

    /// Version 1 of the account kind, as `five` holds it.
    pub(crate) fn account_one(&self) -> Result<Version<Agent>, Failure> {
        self.version_of(ACCOUNT, account(&self.names)?)
    }

    /// A start of a unit of a kind the project declared and no wall took (a version of "no such kind" in the project's shelf), stating
    /// nothing yet: the wall holds no such kind, so the start is refused.
    pub(crate) fn unheld(&self) -> Result<Starting, Failure> {
        started(&self.version_of("no such kind", listing(&self.names)?)?)
    }

    /// A start of a unit of version 2 of the listing kind, which the project declared and the wall never took (it holds version 1 or
    /// none), stating nothing yet.
    pub(crate) fn above(&self) -> Result<Starting, Failure> {
        let (first, _v1) = Shelf::<Entity>::of(self.pwriter.wall()).declared(LISTING, listing(&self.names)?)?;
        started(&first.declared(LISTING, listing(&self.names)?)?.1)
    }

    /// The command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, Failure> {
        self.world.starts(starting)
    }

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, Failure> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// The kind versions the acts of `writer` carried, read from the sealed action facts.
    pub(crate) async fn carried_by(&self, writer: &Writer) -> Result<Vec<Carried>, Failure> {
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
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, Failure> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }
}

/// A unit of a kind that marks one of its facts sensitive states that fact; what the store holds of it, as bytes.
pub(crate) async fn sensitive_as_stored(scene: &Scene) -> Result<Vec<u8>, Failure> {
    let marked = Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(scene.names.account, Sensitivity::Sensitive))?;
    let version = scene.hold("private", marked).await?;
    for (attribute, mark) in [(scene.names.state, Sensitivity::NotSensitive), (scene.names.account, Sensitivity::Sensitive)] {
        let want = Some(mark);
        if version.body().mark(attribute) != want {
            return Err(Failure::unequal("the mark of an attribute of the kind", &want, &version.body().mark(attribute)));
        }
    }
    let stated = started(&version)?.stating(text(scene.names.state, "open")?).stating(text(scene.names.account, "secret name")?);
    ok(scene.writer.apply(scene.starts(&stated)?).await, "a unit states a sensitive fact")?;
    let facts: Vec<record::fact::FactRow<Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
    facts.iter().find(|row| row.unit() == stated.unit() && row.attribute() == scene.names.account).map(|row| row.value().encode()).ok_or_else(|| Failure::missing("fact row of the sensitive fact of the unit", &stated.unit()))
}

impl Scene {
    /// The findings of the seal's verification of `writer`'s wall.
    pub(crate) async fn findings(&self, writer: &Writer) -> Result<usize, Failure> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await?.findings().len())
    }

    /// The report of the seal's verification of `writer`'s wall, whole.
    pub(crate) async fn report(&self, writer: &Writer) -> Result<Report<engine::refusal::Refusal>, Failure> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await?)
    }

    /// The commit number of the block that seals `transaction`, read from the blocks table.
    pub(crate) async fn commit_of(&self, writer: &Writer, transaction: Uuid) -> Result<i64, Failure> {
        let blocks: Vec<BlockRow<Read>> = rows(&self.lane.walls, writer, BlockColumn::Table).await?;
        blocks.into_iter().find(|block| block.sealed() == engine::sealing::Sealed::Act(transaction)).map(|block| block.sequence()).ok_or_else(|| Failure::missing("block that seals the transaction", &transaction))
    }

    /// Runs `statement`, an update built around the engine (the engine has none), and returns the rows it touched.
    pub(crate) async fn around(&self, statement: &UpdateStatement) -> Result<u64, Failure> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        pool.close().await;
        Ok(done.rows_affected())
    }

    /// Changes the value every action fact of `attribute` holds in `writer`'s wall, around the engine; the rows touched.
    pub(crate) async fn forge_act_fact(&self, writer: &Writer, attribute: Uuid) -> Result<u64, Failure> {
        let mut update = Query::update();
        let statement = update
            .table(ActionFactColumn::Table)
            .value(ActionFactColumn::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
            .and_where(Expr::col(ActionFactColumn::Wall).eq(Expr::val(Cell::Id(writer.wall()).value())))
            .and_where(Expr::col(ActionFactColumn::Attribute).eq(Expr::val(Cell::Id(attribute).value())));
        self.around(statement).await
    }

    /// Changes the kind name the start row of `unit` holds, around the engine; the rows touched.
    pub(crate) async fn forge_kind(&self, unit: Uuid) -> Result<u64, Failure> {
        let mut update = Query::update();
        let statement = update
            .table(store::record::start::StartColumn::Table)
            .value(store::record::start::StartColumn::Kind, Expr::val(Cell::Text(String::from("forged")).value()))
            .and_where(Expr::col(store::record::start::StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        self.around(statement).await
    }

    /// Changes the kind version the start row of `unit` holds, around the engine; the rows touched.
    pub(crate) async fn forge_version(&self, unit: Uuid, version: i64) -> Result<u64, Failure> {
        let mut update = Query::update();
        let statement = update
            .table(store::record::start::StartColumn::Table)
            .value(store::record::start::StartColumn::KindVersion, Expr::val(Cell::Int(version).value()))
            .and_where(Expr::col(store::record::start::StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        self.around(statement).await
    }
}

impl Scene {
    /// The command that moves `unit` to the state `state`.
    pub(crate) fn stepping(&self, unit: Uuid, state: &str) -> Result<Command, Failure> {
        Ok(self.world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(text(self.names.state, state)?)))
    }

    /// The command that states `asks` of `unit`.
    pub(crate) fn changing(&self, unit: Uuid, asks: Vec<FactAsk>) -> Result<Command, Failure> {
        let mut change = Changing::new(unit);
        for ask in asks {
            change = change.stating(ask);
        }
        Ok(self.world.command("changes the unit", Vec::new())?.changing(change))
    }
}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, Failure> {
    times.sort_unstable();
    let place = times.len().checked_mul(99).and_then(|held| held.checked_div(100)).ok_or_else(|| Failure::overflow("the place of the 99th percentile"))?;
    times.get(place).copied().ok_or_else(|| Failure::missing("time at the 99th percentile", times))
}

/// How many of `count` were done in `ms` milliseconds, a second.
pub(crate) fn per_second(count: usize, ms: u128) -> Result<u128, Failure> {
    u128::try_from(count)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the rate a second").within(&(count, ms)))
}

/// The speed floor of the cell (founder-rulings.md, 2026-11-09, R15: "Speed floor per cell: 500 writes a second, p99 write 50 ms"): the
/// measured rate and p99 against it, each named with its value when it falls short.
pub(crate) fn meets_floor(what: &str, per_second: u128, p99_micros: u128) -> Result<(), Failure> {
    const FLOOR_WRITES_A_SECOND: u128 = 500;
    const FLOOR_P99_MICROS: u128 = 50_000;
    if per_second < FLOOR_WRITES_A_SECOND {
        return Err(Failure::unequal("the writes a second, at or above R15's floor", &FLOOR_WRITES_A_SECOND, &per_second).within(what));
    }
    if p99_micros > FLOOR_P99_MICROS {
        return Err(Failure::unequal("the p99 of a write in microseconds, at or below R15's 50 ms", &FLOOR_P99_MICROS, &p99_micros).within(what));
    }
    Ok(())
}

/// A start of a unit of `version`, a kind version in force: its kind, its version and its two sides are the version's, stating nothing yet.
pub(crate) fn started<B: Startable>(version: &Version<B>) -> Result<Starting, Failure> {
    Ok(Starting::of_version(version)?)
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(held)?, Stance::Assert))
}

impl Project for Scene {
    fn project(&self) -> Uuid {
        self.pwriter.wall()
    }
}
