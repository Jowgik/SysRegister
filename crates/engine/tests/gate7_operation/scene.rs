//! What the three items share: a project wall that declares kind versions, a business wall that moves to them, the attributes and
//! measures the kinds name, the kinds the checks use (operation kinds with and without time guards, entity kinds that hold value in
//! different measures), the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::Stateful;
use crate::common::{Lane, Sealed, World, lane, ok, rows, shown};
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
pub(crate) fn now() -> Result<i64, String> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?;
    i64::try_from(since.as_micros()).map_err(shown)
}

/// An hour, in microseconds.
pub(crate) const HOUR: i64 = 3_600_000_000;

/// The kind of a registration's unit: a state and a label.
pub(crate) fn tag(names: &Names, label: Sensitivity) -> Result<Entity, String> {
    Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|entity| entity.with(names.label, label)).map_err(shown)
}

/// The kind of a unit that holds value: gold and, when `silver`, silver too; it may owe and hold. `label` marks the label fact.
pub(crate) fn valued(names: &Names, gold: Uuid, silver: bool, label: Sensitivity) -> Result<Entity, String> {
    let both = Sides::declare(Permit::Allowed, Permit::Allowed);
    let base = Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|entity| entity.with(names.label, label)).map_err(shown)?;
    let held = base.valued(both).measuring(gold).map_err(shown)?;
    if silver { held.measuring(names.silver).map_err(shown) } else { Ok(held) }
}

/// The kind of an auction: a state and the time it ends; `mark` marks the end time. With `closing`, the kind's own rule holds the act's
/// time below the end. `access` says whether a primitive act may start its units (open) or only a call of an operation (closed).
pub(crate) fn auction(names: &Names, mark: Sensitivity, closing: bool, access: Access) -> Result<Entity, String> {
    let entity = Entity::new(names.state, "open", Sensitivity::NotSensitive, access).and_then(|entity| entity.with(names.ends, mark)).map_err(shown)?;
    if closing { entity.ruled(Scene::before_the_end(names.ends, Operator::LessThan)?).map_err(shown) } else { Ok(entity) }
}

/// The kind of a unit that states a label and the time it ends, with its own rule: the act's time is below the end. Nothing closes it.
pub(crate) fn period_with_label(names: &Names) -> Result<Entity, String> {
    Entity::new(names.state, "open", Sensitivity::NotSensitive, Access::Open)
        .and_then(|entity| entity.with(names.ends, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.label, Sensitivity::NotSensitive))
        .map_err(shown)?
        .ruled(Scene::before_the_end(names.ends, Operator::LessThan)?)
        .map_err(shown)
}

impl Scene {
    /// The rule: the act's time is `operator` the unit's end.
    pub(crate) fn before_the_end(ends: Uuid, operator: Operator) -> Result<Guard, String> {
        Guard::declared(Operand::ActTime, operator, Operand::Fact { holder: Holder::Unit, attribute: ends, fact_type: FactType::Time }).map_err(shown)
    }
}

/// Version 1 of the registration: one parameter, one step: a start of a unit of the tag kind, stating the parameter as its label.
pub(crate) fn register_one(names: &Names) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")]).map_err(shown)?];
    Operation::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &[]).map_err(shown)
}

/// Version 2 of the registration: two parameters, a start and a state: the state is of an existing unit of the tag kind, the unit
/// parameter `existing`, and states the parameter `note` as its label.
pub(crate) fn register_two(names: &Names) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")]).map_err(shown)?, Bound::state("existing", &[(names.label, "note")]).map_err(shown)?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("note", ParameterType::Fact(FactType::Text)), ("existing", ParameterType::Unit(String::from(TAG)))];
    Operation::declared(&parameters, Primitive::Start, steps, &[]).map_err(shown)
}

/// Version 1 of the registration that states a time, which the tag kind does not describe, on the existing tag: the unit parameter
/// `existing` (a tag) and the parameter `stray`.
pub(crate) fn register_stray(names: &Names) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", TAG, &[(names.label, "name")]).map_err(shown)?, Bound::state("existing", &[(names.ends, "stray")]).map_err(shown)?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("stray", ParameterType::Fact(FactType::Time)), ("existing", ParameterType::Unit(String::from(TAG)))];
    Operation::declared(&parameters, Primitive::Start, steps, &[]).map_err(shown)
}

/// An operation kind that starts a unit of the kind `started` and moves `measure` to it, in the one act: its grant is Move. The unit
/// the value leaves is the unit parameter `from`, an existing buyer; the amount is the parameter `amount`.
pub(crate) fn settle(names: &Names, started: &str, measure: Uuid) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", started, &[(names.label, "name")]).map_err(shown)?, Bound::path(measure, "amount", "from", "unit").map_err(shown)?];
    let parameters = [("name", ParameterType::Fact(FactType::Text)), ("amount", ParameterType::Fact(FactType::Amount)), ("from", ParameterType::Unit(String::from(BUYER)))];
    Operation::declared(&parameters, Primitive::Move, steps, &[]).map_err(shown)
}

/// An operation kind that starts a unit of the auction kind, its time guard `guard`; the parameter `ends 1` is the time the unit ends.
pub(crate) fn guarded(names: &Names, guard: Guard) -> Result<Operation, String> {
    guarded_over(names, AUCTION, 1, guard)
}

/// An operation kind that starts `count` units of the kind `started`, the parameter `ends N` the time the Nth unit ends, its time guard
/// `guard`.
pub(crate) fn guarded_over(names: &Names, started: &str, count: usize, guard: Guard) -> Result<Operation, String> {
    let mut steps = Vec::new();
    let mut parameters = Vec::new();
    for each in 1..=count {
        let ends = format!("ends {each}");
        steps.push(Bound::start(&format!("unit {each}"), started, &[(names.ends, ends.as_str())]).map_err(shown)?);
        parameters.push((ends, FactType::Time));
    }
    let typed: Vec<(&str, unit::operations::ParameterType)> = parameters.iter().map(|(name, fact_type)| (name.as_str(), unit::operations::ParameterType::Fact(fact_type.clone()))).collect();
    Operation::declared(&typed, Primitive::Start, steps, &[]).map_err(shown)?.timed(guard).map_err(shown)
}

/// The guard: the act's time is below the constant `before`.
pub(crate) fn window(names: &Names, before: i64) -> Result<Operation, String> {
    window_over(names, AUCTION, before)
}

/// As `window`, the one unit the call starts of the kind `started`.
pub(crate) fn window_over(names: &Names, started: &str, before: i64) -> Result<Operation, String> {
    guarded_over(names, started, 1, Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact).map_err(shown)?)).map_err(shown)?)
}

/// A fact of a time.
pub(crate) fn time(attribute: Uuid, at: i64) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::time(at).map_err(shown)?, Stance::Assert))
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, String> {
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
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, String> {
        self.named(self.world.bootstrap()?)
    }

    /// `declaring` with every attribute and measure the kinds name besides the wall's state declared.
    fn named(&self, declaring: DeclaringCommand) -> Result<DeclaringCommand, String> {
        let mut declaring = declaring;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        for held in [self.names.silver, self.names.bronze] {
            declaring = declaring.declaring(Declare::Measure(measure::parse(&held.to_string()).map_err(shown)?));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name besides the wall's state, each with its limits: the one list the business wall's setup and the
    /// project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        let times = StatedLimits::time(0, 9_000_000_000_000_000);
        Ok(vec![
            FactDeclaration::parse(&names.label.to_string(), &World::any_text()).map_err(shown)?,
            FactDeclaration::parse(&names.ends.to_string(), &times).map_err(shown)?,
        ])
    }

    /// What the project wall's founding declares beside the state, which its agent kind declares by the world's attribute: every
    /// attribute the kinds name, so the declaration door (JG056) admits each kind it carries, with no act after the founding.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        Self::facts(names)
    }

    /// A project and a business wall: the business wall declares every attribute and measure the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, String> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes and measures")?;
        Ok(scene)
    }

    /// The gold of the world: the measure its bootstrap declares.
    pub(crate) const fn gold(&self) -> Uuid {
        self.world.measure
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?).map_err(shown)?)
    }

    /// The proof that declarations stand for the world's state and every attribute the kinds of this scene name.
    fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        let words = World::any_text();
        let mut all = Vec::new();
        for attribute in [self.names.state, self.names.label, self.names.ends, self.world.attribute] {
            all.push(FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown)?);
        }
        Ok(all)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(version, &self.covers()?).map_err(shown)?)?, version, "the project declares a kind version").await
    }

    /// The versions 1 to `count` of one kind `name`, each body made by `body(n)`, declared by the project in order, none taken by the wall.
    pub(crate) async fn declare_in_project<B: Body + Clone>(&self, name: &str, count: usize, body: impl Fn(usize) -> Result<B, String>) -> Result<Vec<Version<B>>, String> {
        let mut shelf = Shelf::<B>::of(self.pwriter.wall());
        let mut made = Vec::new();
        for each in 1..=count {
            let (next, version) = shelf.declared(name, body(each)?).map_err(shown)?;
            self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?).map_err(shown)?)?, &version, "the project declares a kind version").await?;
            shelf = next;
            made.push(version);
        }
        Ok(made)
    }

    /// The project declares `version` 1 of `name`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?).map_err(shown)?)?, &version, "the project declares a kind").await?;
        self.take(&version).await?;
        Ok(version)
    }

    /// The wall moves to `version`, which the project need not have declared in this scene.
    pub(crate) async fn take<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        ok(self.writer.apply(self.moving(version)?).await, "the wall moves to a kind")
    }

    /// The kinds a value check holds: a tag, a buyer of gold and silver, a drawer of gold only.
    pub(crate) async fn valued_kinds(&self, label: Sensitivity) -> Result<(), String> {
        let _tag = self.hold(TAG, tag(&self.names, label.clone())?).await?;
        let _buyer = self.hold(BUYER, valued(&self.names, self.gold(), true, label.clone())?).await?;
        let _drawer = self.hold(DRAWER, valued(&self.names, self.gold(), false, label)?).await?;
        Ok(())
    }

    /// A start of a unit of `version`, in its first state.
    pub(crate) fn opened(&self, version: &Version<Entity>) -> Result<Starting, String> {
        Ok(started(version)?.stating(text(self.names.state, "open")?))
    }

    /// Version 1 of the tag kind, as `valued_kinds` holds it.
    pub(crate) fn tag_one(&self, label: Sensitivity) -> Result<Version<Entity>, String> {
        self.version_of(TAG, tag(&self.names, label)?)
    }

    /// Version 1 of the buyer kind, as `valued_kinds` holds it.
    pub(crate) fn buyer_one(&self, label: Sensitivity) -> Result<Version<Entity>, String> {
        self.version_of(BUYER, valued(&self.names, self.gold(), true, label.clone())?)
    }

    /// Version 1 of the drawer kind, as `valued_kinds` holds it.
    pub(crate) fn drawer_one(&self, label: Sensitivity) -> Result<Version<Entity>, String> {
        self.version_of(DRAWER, valued(&self.names, self.gold(), false, label)?)
    }

    /// Version 1 of the auction kind a closed bidding scene holds.
    pub(crate) fn auction_one(&self) -> Result<Version<Entity>, String> {
        self.version_of(AUCTION, auction(&self.names, Sensitivity::NotSensitive, false, Access::Closed)?)
    }

    /// The command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, String> {
        self.world.starts(starting)
    }

    /// The command that changes the label of `unit` to `label`.
    pub(crate) fn changing_label(&self, unit: Uuid, label: &str) -> Result<Command, String> {
        Ok(self.world.command("changes the label", Vec::new())?.changing(Changing::new(unit).stating(text(self.names.label, label)?)))
    }

    /// The command that moves `amount` of `measure` from `from` to `to`.
    pub(crate) fn pays(&self, measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Command, String> {
        self.world.command("pays", vec![Move::declared(measure, amount, from, to).map_err(shown)?])
    }

    /// The command that settles: it calls the operation kind `kind` (version 1), which starts a unit and moves `amount` of its measure from
    /// the unit `from`, handed in as the unit parameter, to the unit it starts; the call hands in no unit and no path.
    pub(crate) fn settles(&self, kind: &str, amount: i64, from: Uuid) -> Result<Command, String> {
        let command = self.world.command("settles", Vec::new())?;
        command
            .calling_handing(kind, 1, Primitive::Move, &[("name", FactValue::text("a name").map_err(shown)?), ("amount", FactValue::amount(amount).map_err(shown)?)], &[("from", from)])
            .map_err(shown)
    }

    /// The command as a front delivers it: signed by its origin under the grant the command names, and sent with that trigger.
    pub(crate) fn delivered(command: &Command) -> Result<Command, String> {
        let received = command.signed().map_err(shown)?;
        Ok(command.clone().delivered(received))
    }

    /// The command of the registration: it calls `kind` at `version` under the grant `grant`, handing the argument `name` only; the
    /// writer builds the start of version 1 from the operation's step, the unit's label the argument.
    pub(crate) fn registers_one(&self, kind: &str, version: i64, grant: Primitive, name: &str) -> Result<Command, String> {
        let command = self.world.command("registers", Vec::new())?;
        command.calling(kind, version, grant, &[("name", FactValue::text(name).map_err(shown)?)]).map_err(shown)
    }

    /// The command of the registration at version 2: a call handing the arguments `name` and `note` (`label`) and the existing unit
    /// `existing`; the writer builds the start and the state of the operation's steps.
    pub(crate) fn registers_two(&self, kind: &str, version: i64, grant: Primitive, existing: Uuid, label: &str) -> Result<Command, String> {
        let command = self.world.command("registers and notes", Vec::new())?;
        command.calling_handing(kind, version, grant, &[("name", FactValue::text("a name").map_err(shown)?), ("note", FactValue::text(label).map_err(shown)?)], &[("existing", existing)]).map_err(shown)
    }

    /// The command that calls the guarded operation `kind` at version 1, handing the end time of each unit it starts, `ending`: the
    /// arguments `ends 1`, `ends 2`, and so on.
    pub(crate) fn bids(&self, kind: &str, ending: &[i64]) -> Result<Command, String> {
        let mut arguments = Vec::new();
        for (index, at) in ending.iter().enumerate() {
            arguments.push((format!("ends {}", index.saturating_add(1)), FactValue::time(*at).map_err(shown)?));
        }
        let named: Vec<(&str, FactValue)> = arguments.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
        self.world.command("bids", Vec::new())?.calling(kind, 1, Primitive::Start, &named).map_err(shown)
    }

    /// The unit of the kind `kind` that the act of the transaction `tx` started, read from its start rows.
    pub(crate) async fn started_by(&self, tx: Uuid, kind: &str) -> Result<Uuid, String> {
        let found = self.held_starts().await?.into_iter().find(|row| row.tx() == tx && row.under().name() == kind);
        found.map(|row| row.unit()).ok_or_else(|| format!("the act started no unit of {kind}"))
    }

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// Every holding row of the wall, read back.
    pub(crate) async fn holdings(&self) -> Result<Vec<HoldingRow<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::value::HoldingColumn::Table).await
    }

    /// What `unit` holds in `measure`: the sum of the amounts of its holding rows.
    pub(crate) async fn balance(&self, unit: Uuid, held: Uuid) -> Result<i64, String> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.unit() == unit && row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| String::from("a balance overflowed"))?;
        }
        Ok(sum)
    }

    /// The sum of the amounts of every holding row of `measure`, in the wall: what the whole wall holds in it.
    pub(crate) async fn held_in(&self, held: Uuid) -> Result<i64, String> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| String::from("a sum overflowed"))?;
        }
        Ok(sum)
    }

    /// The kind versions the acts of `writer` carried and every action fact row printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, String> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }

    /// The findings of the seal's verification of `writer`'s wall.
    pub(crate) async fn findings(&self, writer: &Writer) -> Result<usize, String> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?.findings().len())
    }

    /// The report of the seal's verification of `writer`'s wall, whole.
    pub(crate) async fn report(&self, writer: &Writer) -> Result<Report<engine::refusal::Refusal>, String> {
        self.lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)
    }

    /// The commit number of the block that seals `transaction`, read from the blocks table.
    pub(crate) async fn commit_of(&self, writer: &Writer, transaction: Uuid) -> Result<i64, String> {
        let blocks: Vec<BlockRow<Read>> = rows(&self.lane.walls, writer, BlockColumn::Table).await?;
        blocks.into_iter().find(|block| block.sealed() == engine::sealing::Sealed::Act(transaction)).map(|block| block.sequence()).ok_or_else(|| format!("no block seals transaction {transaction}"))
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

    /// Changes the stored bytes of every command row of the wall, around the engine; the rows touched.
    pub(crate) async fn forge_commands(&self) -> Result<u64, String> {
        let mut update = Query::update();
        let statement = update
            .table(engine::recorded::row::CommandColumn::Table)
            .value(engine::recorded::row::CommandColumn::Command, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
            .and_where(Expr::col(engine::recorded::row::CommandColumn::Wall).eq(Expr::val(Cell::Id(self.writer.wall()).value())));
        self.around(statement).await
    }

    /// Changes the amount of every holding row of `unit`, around the engine; the rows touched.
    pub(crate) async fn forge_holding(&self, unit: Uuid, amount: i64) -> Result<u64, String> {
        let mut update = Query::update();
        let statement = update
            .table(store::record::value::HoldingColumn::Table)
            .value(store::record::value::HoldingColumn::Amount, Expr::val(Cell::Int(amount).value()))
            .and_where(Expr::col(store::record::value::HoldingColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        self.around(statement).await
    }
}

/// The wall's current holdings by unit and measure: the sum of each unit's holding rows.
pub(crate) fn totals(rows: &[HoldingRow<Read>]) -> Result<BTreeMap<(Uuid, Uuid), i64>, String> {
    let mut sums: BTreeMap<(Uuid, Uuid), i64> = BTreeMap::new();
    for row in rows {
        let held = sums.entry((row.unit(), row.measure())).or_insert(0);
        *held = held.checked_add(row.amount()).ok_or_else(|| String::from("a balance overflowed"))?;
    }
    Ok(sums)
}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, String> {
    times.sort_unstable();
    let place = times.len().saturating_mul(99).checked_div(100).ok_or_else(|| String::from("no time"))?;
    times.get(place).copied().ok_or_else(|| String::from("no times were taken"))
}

/// How many of `count` were done in `ms` milliseconds, a second.
pub(crate) fn per_second(count: usize, ms: u128) -> Result<u128, String> {
    u128::try_from(count).map_err(shown)?.saturating_mul(1000).checked_div(ms).ok_or_else(|| String::from("no time passed"))
}

/// The speed floor of the cell (founder-rulings.md, 2026-11-09, R15: "Speed floor per cell: 500 writes a second, p99 write 50 ms"): the
/// measured rate and p99 against it, each named with its value when it falls short.
pub(crate) fn meets_floor(what: &str, per_second: u128, p99_micros: u128) -> Result<(), String> {
    const FLOOR_WRITES_A_SECOND: u128 = 500;
    const FLOOR_P99_MICROS: u128 = 50_000;
    if per_second < FLOOR_WRITES_A_SECOND {
        return Err(format!("{what}: {per_second} writes a second is under R15's floor of {FLOOR_WRITES_A_SECOND}"));
    }
    if p99_micros > FLOOR_P99_MICROS {
        return Err(format!("{what}: a p99 of {p99_micros} microseconds is over R15's floor of {FLOOR_P99_MICROS} microseconds (50 ms)"));
    }
    Ok(())
}

/// A start of a unit of `version`, a kind version in force: its kind, its version and its two sides are the version's, stating nothing yet.
pub(crate) fn started<B: Startable>(version: &Version<B>) -> Result<Starting, String> {
    Starting::of_version(version).map_err(shown)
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
