//! What the three items share: a project wall that declares kind versions, a business wall that moves to them, the attributes and
//! measures the kinds name, the kinds the checks use (operation kinds with and without time guards, entity kinds that hold value in
//! different measures), the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::Stateful;
use crate::common::{Lane, Sealed, World, lane, ok, rows};
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::bind::Param;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::sealing::{BlockColumn, BlockRow};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use base::id as measure;
use record::path::Move;
use record::start::Start;
use record::value::{HoldingRow, Permit, Sides};
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, UpdateStatement};
use seal::publish::Publication;
use seal::verify::Report;
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeMap;
use store::action::fact::Column as ActionFactColumn;
use store::stored::Cell;
use support::failure::Failure;
use unit::access::Access;
use unit::operations::{Operation, ParameterType, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version, Startable};
pub(crate) use fixture::shared::{BUYER};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The name of the operation kind whose versions differ in their parameters and steps (item 1).
pub(crate) const REGISTER: &str = "register";
/// The name of the entity kind a registration starts.
pub(crate) const TAG: &str = "tag";
/// The name of the entity kind of a payee: it may owe and hold, in gold only.
pub(crate) const DRAWER: &str = "drawer";
/// The name of the entity kind of an auction: it states the time it ends.
pub(crate) const AUCTION: &str = "auction";
/// The name of the operation kind that starts an auction and holds the act's time below the auction's own end.
pub(crate) const BID: &str = "bid";
/// The name of the operation kind that starts an auction and holds the act's time at or below the auction's own end.
pub(crate) const BID_AT: &str = "bid at";
/// The name of the operation kind that starts two auctions and holds the act's time below each one's own end.
pub(crate) const BID_TWO: &str = "bid two";
/// The name of the operation kind whose time guard is a constant.
pub(crate) const WINDOW: &str = "window";
/// The name of the operation kind that starts a unit of the period kind under a constant time guard.
pub(crate) const WINDOW_PERIOD: &str = "window period";
/// The name of the operation kind that starts a tag and states a time on an existing tag, a fact the tag kind does not describe.
pub(crate) const STRAY: &str = "register stray";
/// The name of the operation kind that starts a buyer and moves gold to it in one act.
pub(crate) const SETTLE: &str = "settle";
/// The name of the operation kind that starts a drawer and moves silver to it in one act.
pub(crate) const SETTLE_SILVER: &str = "settle silver";
/// The name of the operation kind that starts a buyer and moves bronze to it in one act.
pub(crate) const SETTLE_BRONZE: &str = "settle bronze";
/// The name of the entity kind whose own rule holds the act's time below the unit's `ends` fact.
pub(crate) const PERIOD: &str = "period";

/// The attributes and measures of the kinds the checks declare.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) state: Uuid,
    pub(crate) label: Uuid,
    pub(crate) ends: Uuid,
    pub(crate) silver: Uuid,
    pub(crate) bronze: Uuid,
}

impl Names {
    pub(crate) fn new() -> Self {
        Self { state: base::id::issue(), label: base::id::issue(), ends: base::id::issue(), silver: measure::issue(), bronze: measure::issue() }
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

/// The time now, in microseconds since the epoch, as the database's clock reads it on this host.
pub(crate) fn now() -> Result<i64, Failure> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    Ok(i64::try_from(since.as_micros())?)
}

/// An hour, in microseconds.
pub(crate) const HOUR: i64 = 3_600_000_000;

/// The kind of a registration's unit: a state and a label.
pub(crate) fn tag(names: &Names, label: Sensitivity) -> Result<Entity, Failure> {
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|entity| entity.with(names.label, label))?)
}

/// The kind of a unit that holds value: gold and, when `silver`, silver too; it may owe and hold. `label` marks the label fact.
pub(crate) fn valued(names: &Names, gold: Uuid, silver: bool, label: Sensitivity) -> Result<Entity, Failure> {
    let both = Sides::declare(Permit::Allowed, Permit::Allowed);
    let base = Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|entity| entity.with(names.label, label))?;
    let held = base.valued(both).measuring(gold)?;
    if silver { Ok(held.measuring(names.silver)?) } else { Ok(held) }
}

/// The kind of an auction: a state and the time it ends; `mark` marks the end time. With `closing`, the kind's own rule holds the act's
/// time below the end. `access` says whether a primitive act may start its units (open) or only a call of an operation (closed).
pub(crate) fn auction(names: &Names, mark: Sensitivity, closing: bool, access: Access) -> Result<Entity, Failure> {
    let entity = Entity::new(names.state, "open", Sensitivity::NotSensitive, access).and_then(|entity| entity.with(names.ends, mark))?;
    if closing { Ok(entity.ruled(Scene::before_the_end(names.ends, Operator::LessThan)?)?) } else { Ok(entity) }
}

/// The kind of a unit that states a label and the time it ends, with its own rule: the act's time is below the end. Nothing closes it.
pub(crate) fn period_with_label(names: &Names) -> Result<Entity, Failure> {
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open)
        .and_then(|entity| entity.with(names.ends, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.label, Sensitivity::NotSensitive))?
        .ruled(Scene::before_the_end(names.ends, Operator::LessThan)?)?)
}

impl Scene {
    /// The rule: the act's time is `operator` the unit's end.
    pub(crate) fn before_the_end(ends: Uuid, operator: Operator) -> Result<Guard, Failure> {
        Ok(Guard::declared(Operand::ActTime, operator, Operand::Fact { holder: Holder::Unit, attribute: ends, fact_type: FactType::Time })?)
    }
}

/// Version 1 of the registration: one parameter, one step: a start of a unit of the tag kind, stating the parameter as its label.
pub(crate) fn register_one(names: &Names) -> Result<Operation, Failure> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")])?];
    Ok(Operation::declared(&[("name", ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &[])?)
}

/// Version 2 of the registration: two parameters, a start and a state: the state is of an existing unit of the tag kind, the unit
/// parameter `existing`, and states the parameter `note` as its label.
pub(crate) fn register_two(names: &Names) -> Result<Operation, Failure> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")])?, Bound::state("existing", &[(names.label, "note")])?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("note", ParameterType::Fact(FactType::Text)), ("existing", ParameterType::Unit(String::from(TAG)))];
    Ok(Operation::declared(&parameters, Primitive::Start, steps, &[])?)
}

/// Version 1 of the registration that states a time, which the tag kind does not describe, on the existing tag: the unit parameter
/// `existing` (a tag) and the parameter `stray`.
pub(crate) fn register_stray(names: &Names) -> Result<Operation, Failure> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")])?, Bound::state("existing", &[(names.ends, "stray")])?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("stray", ParameterType::Fact(FactType::Time)), ("existing", ParameterType::Unit(String::from(TAG)))];
    Ok(Operation::declared(&parameters, Primitive::Start, steps, &[])?)
}

/// An operation kind that starts a unit of the kind `started` and moves `measure` to it, in the one act: its grant is Move. The unit
/// the value leaves is the unit parameter `from`, an existing buyer; the amount is the parameter `amount`.
pub(crate) fn settle(names: &Names, started: &str, measure: Uuid) -> Result<Operation, Failure> {
    let steps = vec![Bound::start("unit", started, &[(names.label, "name")])?, Bound::path(measure, "amount", "from", "unit")?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("amount", ParameterType::Fact(FactType::Amount)), ("from", ParameterType::Unit(String::from(BUYER)))];
    Ok(Operation::declared(&parameters, Primitive::Move, steps, &[])?)
}

/// An operation kind that starts a unit of the auction kind, its time guard `guard`; the parameter `ends 1` is the time the unit ends.
pub(crate) fn guarded(names: &Names, guard: Guard) -> Result<Operation, Failure> {
    guarded_over(names, AUCTION, 1, guard)
}

/// An operation kind that starts `count` units of the kind `started`, the parameter `ends N` the time the Nth unit ends, its time guard
/// `guard`.
pub(crate) fn guarded_over(names: &Names, started: &str, count: usize, guard: Guard) -> Result<Operation, Failure> {
    let mut steps = Vec::new();
    let mut parameters = Vec::new();
    for each in 1..=count {
        let ends = format!("ends {each}");
        steps.push(Bound::start(&format!("unit {each}"), started, &[(names.ends, ends.as_str())])?);
        parameters.push((ends, FactType::Time));
    }
    let typed: Vec<(&str, ParameterType)> = parameters.iter().map(|(name, fact_type)| (name.as_str(), ParameterType::Fact(fact_type.clone()))).collect();
    Ok(Operation::declared(&typed, Primitive::Start, steps, &[])?.timed(guard)?)
}

/// The guard: the act's time is below the constant `before`.
pub(crate) fn window(names: &Names, before: i64) -> Result<Operation, Failure> {
    window_over(names, AUCTION, before)
}

/// As `window`, the one unit the call starts of the kind `started`.
pub(crate) fn window_over(names: &Names, started: &str, before: i64) -> Result<Operation, Failure> {
    guarded_over(names, started, 1, Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact)?))?)
}

/// A fact of a time.
pub(crate) fn time(attribute: Uuid, at: i64) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::time(at)?, Stance::Assert))
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, Failure> {
        let lane = lane().await?;
        let names = Names::new();
        let mut world = World::generic();
        world.attribute = names.state;
        let mut projected = world.project_world();
        projected.founded_with = Self::project_facts(&names)?;
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, defines, world, writer, names, sealed: Sealed::new() })
    }

    /// The command that declares every attribute and measure the kinds name.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, Failure> {
        self.named(self.world.bootstrap()?)
    }

    /// `declaring` with every attribute and measure the kinds name besides the wall's state declared.
    fn named(&self, declaring: DeclaringCommand) -> Result<DeclaringCommand, Failure> {
        let mut declaring = declaring;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        for held in [self.names.silver, self.names.bronze] {
            declaring = declaring.declaring(Declare::Measure(measure::parse(&held.to_string())?));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name besides the wall's state, each with its limits: the one list the business wall's setup and the
    /// project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
        let times = StatedLimits::time(0, 9_000_000_000_000_000);
        Ok(vec![
            FactDeclaration::parse(&names.label.to_string(), &World::any_text())?,
            FactDeclaration::parse(&names.ends.to_string(), &times)?,
        ])
    }

    /// What the project wall's founding declares beside the state, which its agent kind declares by the world's attribute: every
    /// attribute the kinds name, so the declaration door (JG056) admits each kind it carries, with no act after the founding.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
        Self::facts(names)
    }

    /// A project and a business wall: the business wall declares every attribute and measure the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, Failure> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes and measures")?;
        Ok(scene)
    }

    /// The gold of the world: the measure its bootstrap declares.
    pub(crate) const fn gold(&self) -> Uuid {
        self.world.measure
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, Failure> {
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?)?)
    }

    /// The proof that declarations stand for the world's state and every attribute the kinds of this scene name.
    fn covers(&self) -> Result<Vec<FactDeclaration>, Failure> {
        let words = World::any_text();
        let mut all = Vec::new();
        for attribute in [self.names.state, self.names.label, self.names.ends, self.world.attribute] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &words)?);
        }
        Ok(all)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), Failure> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(version, &self.covers()?)?)?, version, "the project declares a kind version").await
    }

    /// The versions 1 to `count` of one kind `name`, each body made by `body(n)`, declared by the project in order, none taken by the wall.
    pub(crate) async fn declare_in_project<B: Body + Clone>(&self, name: &str, count: usize, body: impl Fn(usize) -> Result<B, Failure>) -> Result<Vec<Version<B>>, Failure> {
        let mut versions_held = Shelf::<B>::of(self.pwriter.wall());
        let mut made = Vec::new();
        for each in 1..=count {
            let (next, version) = versions_held.declared(name, body(each)?)?;
            self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?)?)?, &version, "the project declares a kind version").await?;
            versions_held = next;
            made.push(version);
        }
        Ok(made)
    }

    /// The project declares `version` 1 of `name`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, Failure> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?)?)?, &version, "the project declares a kind").await?;
        self.take(&version).await?;
        Ok(version)
    }

    /// The wall moves to `version`, which the project need not have declared in this scene.
    pub(crate) async fn take<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), Failure> {
        ok(self.writer.apply(self.moving(version)?).await, "the wall moves to a kind")
    }

    /// The kinds a value check holds: a tag, a buyer of gold and silver, a drawer of gold only.
    pub(crate) async fn valued_kinds(&self, label: Sensitivity) -> Result<(), Failure> {
        let _tag = self.hold(TAG, tag(&self.names, label.clone())?).await?;
        let _buyer = self.hold(BUYER, valued(&self.names, self.gold(), true, label.clone())?).await?;
        let _drawer = self.hold(DRAWER, valued(&self.names, self.gold(), false, label)?).await?;
        Ok(())
    }

    /// A start of a unit of `version`, in its first state.
    pub(crate) fn opened(&self, version: &Version<Entity>) -> Result<Starting, Failure> {
        Ok(started(version)?.stating(text(self.names.state, "open")?))
    }

    /// Version 1 of the tag kind, as `valued_kinds` holds it.
    pub(crate) fn tag_one(&self, label: Sensitivity) -> Result<Version<Entity>, Failure> {
        self.version_of(TAG, tag(&self.names, label)?)
    }

    /// Version 1 of the buyer kind, as `valued_kinds` holds it.
    pub(crate) fn buyer_one(&self, label: Sensitivity) -> Result<Version<Entity>, Failure> {
        self.version_of(BUYER, valued(&self.names, self.gold(), true, label)?)
    }

    /// Version 1 of the drawer kind, as `valued_kinds` holds it.
    pub(crate) fn drawer_one(&self, label: Sensitivity) -> Result<Version<Entity>, Failure> {
        self.version_of(DRAWER, valued(&self.names, self.gold(), false, label)?)
    }

    /// Version 1 of the auction kind a closed bidding scene holds.
    pub(crate) fn auction_one(&self) -> Result<Version<Entity>, Failure> {
        self.version_of(AUCTION, auction(&self.names, Sensitivity::NotSensitive, false, Access::Closed)?)
    }

    /// The command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, Failure> {
        self.world.starts(starting)
    }

    /// The command that changes the label of `unit` to `label`.
    pub(crate) fn changing_label(&self, unit: Uuid, label: &str) -> Result<Command, Failure> {
        Ok(self.world.command("changes the label", Vec::new())?.changing(Changing::new(unit).stating(text(self.names.label, label)?)))
    }

    /// The command that moves `amount` of `measure` from `from` to `to`.
    pub(crate) fn pays(&self, measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Command, Failure> {
        self.world.command("pays", vec![Move::declared(measure, amount, from, to)?])
    }

    /// The command that settles: it calls the operation kind `kind` (version 1), which starts a unit and moves `amount` of its measure from
    /// the unit `from`, handed in as the unit parameter, to the unit it starts; the call hands in no unit and no path.
    pub(crate) fn settles(&self, kind: &str, amount: i64, from: Uuid) -> Result<Command, Failure> {
        let command = self.world.command("settles", Vec::new())?;
        Ok(command.calling_handing(kind, 1, Primitive::Move, &[("name", FactValue::text("a name")?), ("amount", FactValue::amount(amount)?)], &[("from", from)])?)
    }

    /// The command as a front delivers it: signed by its origin under the grant the command names, and sent with that trigger.
    pub(crate) fn delivered(command: &Command) -> Result<Command, Failure> {
        let received = command.signed()?;
        Ok(command.clone().delivered(received))
    }

    /// The command of the registration: it calls `kind` at `version` under the grant `grant`, handing the argument `name` only; the
    /// writer builds the start of version 1 from the operation's step, the unit's label the argument.
    pub(crate) fn registers_one(&self, kind: &str, version: i64, grant: Primitive, name: &str) -> Result<Command, Failure> {
        let command = self.world.command("registers", Vec::new())?;
        Ok(command.calling(kind, version, grant, &[("name", FactValue::text(name)?)])?)
    }

    /// The command of the registration at version 2: a call handing the arguments `name` and `note` (`label`) and the existing unit
    /// `existing`; the writer builds the start and the state of the operation's steps.
    pub(crate) fn registers_two(&self, kind: &str, version: i64, grant: Primitive, existing: Uuid, label: &str) -> Result<Command, Failure> {
        let command = self.world.command("registers and notes", Vec::new())?;
        Ok(command.calling_handing(kind, version, grant, &[("name", FactValue::text("a name")?), ("note", FactValue::text(label)?)], &[("existing", existing)])?)
    }

    /// The command that calls the guarded operation `kind` at version 1, handing the end time of each unit it starts, `ending`: the
    /// arguments `ends 1`, `ends 2`, and so on.
    pub(crate) fn bids(&self, kind: &str, ending: &[i64]) -> Result<Command, Failure> {
        let mut arguments = Vec::new();
        for (index, at) in ending.iter().enumerate() {
            arguments.push((format!("ends {}", index.checked_add(1).ok_or_else(|| Failure::overflow("the place of an end"))?), FactValue::time(*at)?));
        }
        let named: Vec<(&str, FactValue)> = arguments.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
        Ok(self.world.command("bids", Vec::new())?.calling(kind, 1, Primitive::Start, &named)?)
    }

    /// The unit of the kind `kind` that the act of the transaction `tx` started, read from its start rows.
    pub(crate) async fn started_by(&self, tx: Uuid, kind: &str) -> Result<Uuid, Failure> {
        let found = self.held_starts().await?.into_iter().find(|row| row.tx() == tx && row.under().name() == kind);
        found.map(|row| row.unit()).ok_or_else(|| Failure::missing("unit of this kind the act of this transaction started", &(tx, kind)))
    }

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, Failure> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// Every holding row of the wall, read back.
    pub(crate) async fn holdings(&self) -> Result<Vec<HoldingRow<Read>>, Failure> {
        rows(&self.lane.walls, &self.writer, store::record::value::HoldingColumn::Table).await
    }

    /// What `unit` holds in `measure`: the sum of the amounts of its holding rows.
    pub(crate) async fn balance(&self, unit: Uuid, held: Uuid) -> Result<i64, Failure> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.unit() == unit && row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| Failure::overflow("a balance"))?;
        }
        Ok(sum)
    }

    /// The sum of the amounts of every holding row of `measure`, in the wall: what the whole wall holds in it.
    pub(crate) async fn held_in(&self, held: Uuid) -> Result<i64, Failure> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| Failure::overflow("the sum of a measure"))?;
        }
        Ok(sum)
    }

    /// The kind versions the acts of `writer` carried and every action fact row printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, Failure> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }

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

    /// Changes the stored bytes of every command row of the wall, around the engine; the rows touched.
    pub(crate) async fn forge_commands(&self) -> Result<u64, Failure> {
        let mut update = Query::update();
        let statement = update
            .table(engine::recorded::row::CommandColumn::Table)
            .value(engine::recorded::row::CommandColumn::Command, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
            .and_where(Expr::col(engine::recorded::row::CommandColumn::Wall).eq(Expr::val(Cell::Id(self.writer.wall()).value())));
        self.around(statement).await
    }

    /// Changes the amount of every holding row of `unit`, around the engine; the rows touched.
    pub(crate) async fn forge_holding(&self, unit: Uuid, amount: i64) -> Result<u64, Failure> {
        let mut update = Query::update();
        let statement = update
            .table(store::record::value::HoldingColumn::Table)
            .value(store::record::value::HoldingColumn::Amount, Expr::val(Cell::Int(amount).value()))
            .and_where(Expr::col(store::record::value::HoldingColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        self.around(statement).await
    }
}

/// The wall's current holdings by unit and measure: the sum of each unit's holding rows.
pub(crate) fn totals(rows: &[HoldingRow<Read>]) -> Result<BTreeMap<(Uuid, Uuid), i64>, Failure> {
    let mut sums: BTreeMap<(Uuid, Uuid), i64> = BTreeMap::new();
    for row in rows {
        let held = sums.entry((row.unit(), row.measure())).or_insert(0);
        *held = held.checked_add(row.amount()).ok_or_else(|| Failure::overflow("a balance"))?;
    }
    Ok(sums)
}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, Failure> {
    times.sort_unstable();
    let place = times.len().checked_mul(99).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| Failure::overflow("the place of the 99th percentile"))?;
    times.get(place).copied().ok_or_else(|| Failure::missing("time at the 99th percentile", &*times))
}

/// How many of `count` were done in `ms` milliseconds, a second.
pub(crate) fn per_second(count: usize, ms: u128) -> Result<u128, Failure> {
    u128::try_from(count)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the count done a second in the time passed").within(&(count, ms)))
}

/// The speed floor of the cell (founder-rulings.md, 2026-11-09, R15: "Speed floor per cell: 500 writes a second, p99 write 50 ms"): the
/// measured rate and p99 against it, each named with its value when it falls short.
pub(crate) fn meets_floor(what: &str, per_second: u128, p99_micros: u128) -> Result<(), Failure> {
    const FLOOR_WRITES_A_SECOND: u128 = 500;
    const FLOOR_P99_MICROS: u128 = 50_000;
    if per_second < FLOOR_WRITES_A_SECOND {
        return Err(Failure::unequal("the writes a second, at or over R15's floor", &FLOOR_WRITES_A_SECOND, &per_second).within(what));
    }
    if p99_micros > FLOOR_P99_MICROS {
        return Err(Failure::unequal("the p99 in microseconds, at or under R15's 50 ms", &FLOOR_P99_MICROS, &p99_micros).within(what));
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
