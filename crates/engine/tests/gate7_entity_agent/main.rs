//! Gate 7, "Entity and Agent" (docs/design-gates.md): the four items, each held to the fifteen bars of design/core-rules.md by its
//! own tests, named by their bar (`immutable_`, `deterministic_`, `ssot_`, `connected_`, `correct_`, `enforced_`, `atomic_`,
//! `isolated_`, `concurrent_`, `audited_`, `compile_proof_`, `load_`, `private_`). Compatibility (bar 12) is N/A before a first
//! release and mutant (bar 13) is out by the founder's word, so neither has a test. The four items:
//!
//! 1. A unit starts only in its kind's first state and moves only by its declared steps (`item1`).
//! 2. A fact the kind does not describe is refused; a fact is checked against its type and limits (`item2`).
//! 3. Every declared rule is judged with the generic operators on every act (`item3`).
//! 4. Agent has the state every realized unit has, design.md 4.8 (`item4`).
//!
//! Each good case has its refusal beside it, each checked by its variant and code. No assert macro (clippy.toml): each check
//! returns `Result<(), Failure>`.

mod common;
mod proof;

use unit::records::Stateful;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use common::{Lane, Sealed, World, applied, denied, lane, lane_of, ok, rows, run, trigger_of, triggers};
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::declaration::refusal::FactRefusal;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use base::id as attribute;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use store::stored::Cell;
use support::failure::Failure;
use tokio::sync::Barrier;
use transaction::outcome::Outcome as Recorded;
use unit::agent::Agent;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Class, Shelf, Version};
pub(crate) use fixture::shared::{number, outcome_name};
pub(crate) use fixture::carry::carry;
use fixture::lane::Writers;

// ---- the names, the kinds and the wall every check uses ----

/// The attributes the kinds describe, and one a wall declares that no kind describes.
#[derive(Debug, Clone)]
struct Names {
    state: Uuid,
    price: Uuid,
    ask: Uuid,
    note: Uuid,
    secret: Uuid,
    stray: Uuid,
    agent_state: Uuid,
    name: Uuid,
    age: Uuid,
}

impl Names {
    fn new() -> Self {
        Self {
            state: attribute::issue(),
            price: attribute::issue(),
            ask: attribute::issue(),
            note: attribute::issue(),
            secret: attribute::issue(),
            stray: attribute::issue(),
            agent_state: attribute::issue(),
            name: attribute::issue(),
            age: attribute::issue(),
        }
    }
}

fn number_of(attribute: Uuid, fact_type: FactType) -> Operand {
    Operand::Fact { holder: Holder::Unit, attribute, fact_type }
}

/// The listing kind: a state `open` with steps to `sold` and `withdrawn`, a price below the asking, a price of at least 1 and an
/// asking that is not 999. Version 2 adds the step back to `open`, describes the stray attribute and loosens the price to at most
/// the asking.
fn listing(names: &Names, second: bool) -> Result<Entity, Failure> {
    let price = number_of(names.price, FactType::Number);
    let ask = number_of(names.ask, FactType::Number);
    let order = if second { Operator::LessThanOrEqual } else { Operator::LessThan };
    let below = Guard::declared(price.clone(), order, ask.clone())?;
    let at_least_one = Guard::declared(price, Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(1))))?;
    let not_999 = Guard::declared(ask, Operator::NotEqual, Operand::Constant(Value::fact(FactValue::number(999))))?;
    let mut kind = Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "sold"))
        .and_then(|entity| entity.then("open", "withdrawn"))
        .and_then(|entity| entity.with(names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.ask, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.note, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.secret, Sensitivity::Sensitive))
        .and_then(|entity| entity.ruled(below))
        .and_then(|entity| entity.ruled(at_least_one))
        .and_then(|entity| entity.ruled(not_999))?;
    if second {
        kind = kind.then("sold", "open").and_then(|entity| entity.with(names.stray, Sensitivity::NotSensitive))?;
    }
    Ok(kind)
}

/// The staff kind, an agent: a state `active` with steps to `suspended` and back, a sensitive name and an age of at least 18.
/// Version 2 adds the step from `suspended` to `retired`.
fn staff(names: &Names, second: bool) -> Result<Agent, Failure> {
    let adult = Guard::declared(number_of(names.age, FactType::Number), Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(18))))?;
    let mut kind = Agent::new(names.agent_state, "active", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|agent| agent.then("active", "suspended"))
        .and_then(|agent| agent.then("suspended", "active"))
        .and_then(|agent| agent.with(names.name, Sensitivity::Sensitive))
        .and_then(|agent| agent.with(names.age, Sensitivity::NotSensitive))
        .and_then(|agent| agent.ruled(adult))?;
    if second {
        kind = kind.then("suspended", "retired")?;
    }
    Ok(kind)
}

/// The window kind: an act is judged by the rule that its time is before `until`, so every act of a unit of the kind is, and one
/// after `until` is refused.
fn window(names: &Names, until: i64) -> Result<Entity, Failure> {
    let before = Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(until).map(Value::fact)?))?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.note, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(before))?)
}

fn now_micros() -> Result<i64, Failure> {
    let micros = SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros();
    Ok(i64::try_from(micros)?)
}

/// A wall of units under the kinds, and the project that declared them: the commands that built the wall are kept, so a replay
/// builds it the same.
struct Fix {
    lane: Lane,
    names: Names,
    project: Uuid,
    walls: Vec<(World, Writer)>,
    setup: Vec<Vec<Command>>,
    covers: Vec<FactDeclaration>,
    /// The project's sealed acts that declared the versions the walls move to.
    sealed: Sealed,
    window_one: Version<Entity>,
    listing_two: Version<Entity>,
    staff_two: Version<Agent>,
}

impl Fix {
    fn world(&self, wall: usize) -> Result<&World, Failure> {
        self.walls.get(wall).map(|(world, _writer)| world).ok_or_else(|| Failure::missing("wall at this place", &wall))
    }

    /// Move wall `wall` to version 2 of `kind`, the project's declared one.
    async fn upgrade(&self, wall: usize, kind: &str) -> Result<(), Failure> {
        let command = match kind {
            "listing" => carry(self.world(wall)?, &Carried::moved(self.project, &self.listing_two, self.sealed.of(&self.listing_two)?, &self.covers)?)?,
            "staff" => carry(self.world(wall)?, &Carried::moved(self.project, &self.staff_two, self.sealed.of(&self.staff_two)?, &self.covers)?)?,
            other => return Err(Failure::missing("second version of the kind", other)),
        };
        ok(self.writer(wall)?.apply(command).await, "the wall moves to version 2")
    }

    fn start(&self, wall: usize, starting: &Starting) -> Result<Command, Failure> {
        self.world(wall)?.starts(starting)
    }

    fn change(&self, wall: usize, changing: Changing) -> Result<Command, Failure> {
        Ok(self.world(wall)?.command("changes a unit", Vec::new())?.changing(changing))
    }
}

/// A project and `count` walls on a lane of `connections` connections, each wall on version 1 of listing, staff and window. The
/// window ends `window_ms` after the walls are built.
async fn fixture_on(lane: Lane, count: usize, window_ms: i64) -> Result<Fix, Failure> {
    let names = Names::new();
    let sealed = Sealed::new();
    let mut projected = World::generic();
    projected.attribute = names.state;
    let (pworld, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
    let until = now_micros()?.checked_add(window_ms.checked_mul(1000).ok_or_else(|| Failure::overflow("the end of the window"))?).ok_or_else(|| Failure::overflow("the end of the window"))?;
    let words = World::any_text();
    let numbers = StatedLimits::number(0, 1_000_000);
    let ages = StatedLimits::number(0, 150);
    let short = StatedLimits::text(1, 20, engine::declaration::format::every());
    let declare = |attribute: Uuid, limits: &StatedLimits| FactDeclaration::parse(&attribute.to_string(), limits).map(Declare::Fact);
    // The project declares every attribute the kinds name, the act that carries a kind version being judged by them (JG056): the
    // declarations are made once, and the proof of them (`Covers`) is made from the same ones the project's act declares.
    let project_facts = [
        (names.price, &numbers),
        (names.ask, &numbers),
        (names.stray, &numbers),
        (names.age, &ages),
        (names.note, &short),
        (names.secret, &words),
        (names.agent_state, &words),
        (names.name, &words),
    ]
    .into_iter()
    .map(|(attribute, limits)| FactDeclaration::parse(&attribute.to_string(), limits))
    .collect::<Result<Vec<FactDeclaration>, _>>()?;
    // The project's founding act declares the state, which its agent kind states by the world's attribute.
    let mut covers = vec![FactDeclaration::parse(&names.state.to_string(), &words)?];
    covers.extend(project_facts.iter().cloned());
    let mut declaring = pworld.declaring("declares the attributes the kinds name")?;
    for fact in &project_facts {
        declaring = declaring.declaring(Declare::Fact(fact.clone()));
    }
    ok(pwriter.apply(declaring).await, "the project declares the attributes the kinds name")?;
    let (shelf, listing_one) = Shelf::<Entity>::of(pwriter.wall()).declared("listing", listing(&names, false)?)?;
    let (_shelf, listing_two) = shelf.declared("listing", listing(&names, true)?)?;
    let (shelf, staff_one) = Shelf::<Agent>::of(pwriter.wall()).declared("staff", staff(&names, false)?)?;
    let (_shelf, staff_two) = shelf.declared("staff", staff(&names, true)?)?;
    let (_shelf, window_one) = Shelf::<Entity>::of(pwriter.wall()).declared("window", window(&names, until)?)?;
    for version in [&listing_one, &listing_two, &window_one] {
        sealed.declared(&lane.walls, &pwriter, carry(&pworld, &defines.defines(version, &covers)?)?, version, "the project declares a version").await?;
    }
    for version in [&staff_one, &staff_two] {
        sealed.declared(&lane.walls, &pwriter, carry(&pworld, &defines.defines(version, &covers)?)?, version, "the project declares a version").await?;
    }
    let mut walls = Vec::new();
    let mut setup = Vec::new();
    for _each in 0..count {
        let mut world = World::generic();
        world.attribute = names.state;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let declaring = world
            .bootstrap()?
            .declaring(declare(names.price, &numbers)?)
            .declaring(declare(names.ask, &numbers)?)
            .declaring(declare(names.stray, &numbers)?)
            .declaring(declare(names.age, &ages)?)
            .declaring(declare(names.note, &short)?)
            .declaring(declare(names.secret, &words)?)
            .declaring(declare(names.agent_state, &words)?)
            .declaring(declare(names.name, &words)?);
        let mut commands: Vec<Command> = vec![declaring.into()];
        let moved = [
            Carried::moved(pwriter.wall(), &listing_one, sealed.of(&listing_one)?, &covers)?,
            Carried::moved(pwriter.wall(), &staff_one, sealed.of(&staff_one)?, &covers)?,
            Carried::moved(pwriter.wall(), &window_one, sealed.of(&window_one)?, &covers)?,
        ];
        for carried in &moved {
            commands.push(carry(&world, carried)?);
        }
        for command in &commands {
            ok(writer.apply(command.clone()).await, "the wall is built")?;
        }
        walls.push((world, writer));
        setup.push(commands);
    }
    Ok(Fix { lane, names, project: pwriter.wall(), walls, setup, covers, sealed, window_one, listing_two, staff_two })
}

async fn fixture(count: usize) -> Result<Fix, Failure> {
    fixture_on(lane().await?, count, 60_000).await
}

// ---- starts and changes ----

/// Version 1 of the listing kind, the one a wall holds in force; the start takes its sides and its state from it. The wall named
/// is no part of what a start reads from a version.
fn listing_v1(names: &Names) -> Result<Version<Entity>, Failure> {
    Ok(Shelf::<Entity>::of(Uuid::nil()).declared("listing", listing(names, false)?).map(|(_shelf, version)| version)?)
}

/// Version 1 of the staff kind, the one a wall holds in force.
fn staff_v1(names: &Names) -> Result<Version<Agent>, Failure> {
    Ok(Shelf::<Agent>::of(Uuid::nil()).declared("staff", staff(names, false)?).map(|(_shelf, version)| version)?)
}

/// A start of version 2 of the listing kind, which the project declared and no wall took: the typed door gives its kind, its version
/// and its sides, and the wall holds only version 1.
fn listing_above(names: &Names) -> Result<Starting, Failure> {
    let (first, _v1) = Shelf::<Entity>::of(Uuid::nil()).declared("listing", listing(names, false)?)?;
    Ok(Starting::of_version(&first.declared("listing", listing(names, true)?)?.1)?)
}

/// A start of version 2 of the staff kind, which the project declared and no wall took.
fn staff_above(names: &Names) -> Result<Starting, Failure> {
    let (first, _v1) = Shelf::<Agent>::of(Uuid::nil()).declared("staff", staff(names, false)?)?;
    Ok(Starting::of_version(&first.declared("staff", staff(names, true)?)?.1)?)
}

/// A start of a kind the project declared and no wall took: no wall holds it, so a start of it is refused.
fn unheld_start(names: &Names) -> Result<Starting, Failure> {
    Ok(Starting::of_version(&Shelf::<Entity>::of(Uuid::nil()).declared("no such kind", listing(names, false)?)?.1)?)
}

/// A start of a listing in `state` (none: no state stated), at `price` and `ask`, with more facts.
fn listing_start(names: &Names, state: Option<&str>, price: i64, ask: i64, more: Vec<FactAsk>) -> Result<Starting, Failure> {
    let mut start = Starting::of_version(&listing_v1(names)?)?;
    if let Some(held) = state {
        start = start.stating(text(names.state, held)?);
    }
    start = start.stating(number(names.price, price)).stating(number(names.ask, ask));
    for fact in more {
        start = start.stating(fact);
    }
    Ok(start)
}

/// A start of a staff agent in `state` (none: no state stated), named `who`, aged `years`.
fn staff_start(names: &Names, state: Option<&str>, who: &str, years: i64) -> Result<Starting, Failure> {
    let mut start = Starting::of_version(&staff_v1(names)?)?;
    if let Some(held) = state {
        start = start.stating(text(names.agent_state, held)?);
    }
    Ok(start.stating(text(names.name, who)?).stating(number(names.age, years)))
}

fn moving(unit: Uuid, asks: Vec<FactAsk>) -> Changing {
    let mut changing = Changing::new(unit);
    for ask in asks {
        changing = changing.stating(ask);
    }
    changing
}

fn kind_cause(refusal: KindRefusal) -> Cause {
    Cause::Kind(Rule::Unit(refusal))
}

fn step_refused() -> Cause {
    Cause::Kind(Rule::StateStepNotAllowed)
}

// ---- the four items as cases the bars run over ----

/// Two changes of one unit that race: when the kind's rules let only one of them stand, exactly one applies.
struct Racers {
    left: fn(&Names, Uuid) -> Result<Changing, Failure>,
    right: fn(&Names, Uuid) -> Result<Changing, Failure>,
}

/// One item: a good start and a bad one with the cause it is refused with, a good change and a bad one, a change the version 1 of
/// the kind refuses and the version 2 allows, a sensitive fact, and, when the kind's rules can make two acts race, the race.
struct Case {
    item: u8,
    kind: &'static str,
    class: Class,
    good: fn(&Names) -> Result<Starting, Failure>,
    /// The facts one `good` start states: an act of starts holds at most `transaction::ceiling::FACTS` facts.
    facts_per_start: usize,
    bad: fn(&Names) -> Result<Starting, Failure>,
    bad_cause: Cause,
    next_good: fn(&Names, Uuid) -> Result<Changing, Failure>,
    next_bad: fn(&Names, Uuid) -> Result<Changing, Failure>,
    next_cause: Cause,
    probe: fn(&Names, Uuid) -> Result<Changing, Failure>,
    probe_cause: Cause,
    racers: Option<Racers>,
    racers_cause: Cause,
    sensitive: fn(&Names) -> Result<Starting, Failure>,
    /// A start of version 2 of the case's kind, which the project declared and the wall never took.
    above: fn(&Names) -> Result<Starting, Failure>,
    plain: &'static str,
}

fn item1() -> Case {
    Case {
        item: 1,
        kind: "listing",
        class: Class::Entity,
        good: |n| listing_start(n, Some("open"), 5, 10, Vec::new()),
        facts_per_start: 3,
        bad: |n| listing_start(n, Some("sold"), 5, 10, Vec::new()),
        bad_cause: kind_cause(KindRefusal::StartStateWrong),
        next_good: |n, unit| Ok(moving(unit, vec![text(n.state, "sold")?])),
        next_bad: |n, unit| Ok(moving(unit, vec![text(n.state, "bogus")?])),
        next_cause: step_refused(),
        probe: |n, unit| Ok(moving(unit, vec![text(n.state, "open")?])),
        probe_cause: step_refused(),
        racers: Some(Racers { left: |n, unit| Ok(moving(unit, vec![text(n.state, "sold")?])), right: |n, unit| Ok(moving(unit, vec![text(n.state, "withdrawn")?])) }),
        racers_cause: step_refused(),
        sensitive: |n| listing_start(n, Some("open"), 5, 10, vec![text(n.secret, PLAIN)?]),
        above: listing_above,
        plain: PLAIN,
    }
}

fn item2() -> Case {
    Case {
        item: 2,
        kind: "listing",
        class: Class::Entity,
        good: |n| listing_start(n, Some("open"), 5, 10, vec![text(n.note, "hello")?]),
        facts_per_start: 4,
        bad: |n| listing_start(n, Some("open"), 5, 10, vec![number(n.stray, 1)]),
        bad_cause: kind_cause(KindRefusal::AttributeNotInKind),
        next_good: |n, unit| Ok(moving(unit, vec![text(n.note, "world")?])),
        next_bad: |n, unit| Ok(moving(unit, vec![text(n.note, "a note of more than twenty characters")?])),
        next_cause: Cause::Fact(FactRefusal::FactTooLong),
        probe: |n, unit| Ok(moving(unit, vec![number(n.stray, 1)])),
        probe_cause: kind_cause(KindRefusal::AttributeNotInKind),
        racers: None,
        racers_cause: kind_cause(KindRefusal::AttributeNotInKind),
        sensitive: |n| listing_start(n, Some("open"), 5, 10, vec![text(n.secret, PLAIN)?]),
        above: listing_above,
        plain: PLAIN,
    }
}

fn item3() -> Case {
    Case {
        item: 3,
        kind: "listing",
        class: Class::Entity,
        good: |n| listing_start(n, Some("open"), 5, 10, Vec::new()),
        facts_per_start: 3,
        bad: |n| listing_start(n, Some("open"), 10, 10, Vec::new()),
        bad_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)),
        next_good: |n, unit| Ok(moving(unit, vec![number(n.price, 9)])),
        next_bad: |n, unit| Ok(moving(unit, vec![number(n.ask, 5)])),
        next_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)),
        probe: |n, unit| Ok(moving(unit, vec![number(n.price, 10)])),
        probe_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)),
        racers: Some(Racers { left: |n, unit| Ok(moving(unit, vec![number(n.price, 9)])), right: |n, unit| Ok(moving(unit, vec![number(n.ask, 8)])) }),
        racers_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)),
        sensitive: |n| listing_start(n, Some("open"), 5, 10, vec![text(n.secret, PLAIN)?]),
        above: listing_above,
        plain: PLAIN,
    }
}

fn item4() -> Case {
    Case {
        item: 4,
        kind: "staff",
        class: Class::Agent,
        good: |n| staff_start(n, Some("active"), "Rahim", 30),
        facts_per_start: 3,
        bad: |n| staff_start(n, Some("suspended"), "Rahim", 30),
        bad_cause: kind_cause(KindRefusal::StartStateWrong),
        next_good: |n, unit| Ok(moving(unit, vec![text(n.agent_state, "suspended")?])),
        next_bad: |n, unit| Ok(moving(unit, vec![text(n.agent_state, "bogus")?])),
        next_cause: step_refused(),
        probe: |n, unit| Ok(moving(unit, vec![text(n.agent_state, "retired")?])),
        probe_cause: step_refused(),
        racers: None,
        racers_cause: step_refused(),
        sensitive: |n| staff_start(n, Some("active"), PLAIN, 30),
        above: staff_above,
        plain: PLAIN,
    }
}

const PLAIN: &str = "plain-secret-xyz";

// ---- reading the record back ----

async fn unit_rows(fix: &Fix, wall: usize) -> Result<Vec<Start<Read>>, Failure> {
    rows(&fix.lane.walls, fix.writer(wall)?, store::record::start::StartColumn::Table).await
}

async fn fact_rows(fix: &Fix, wall: usize) -> Result<Vec<record::fact::FactRow<Read>>, Failure> {
    rows(&fix.lane.walls, fix.writer(wall)?, store::record::fact::FactColumn::Table).await
}

async fn image_of(fix: &Fix, wall: usize) -> Result<common::Image, Failure> {
    common::image(&fix.lane.walls, fix.writer(wall)?).await
}

/// Start a good unit of the case on wall 0 and return its id.
async fn started(fix: &Fix, case: &Case) -> Result<Uuid, Failure> {
    let start = (case.good)(&fix.names)?;
    ok(fix.send(0, fix.start(0, &start)?).await?, "a good start")?;
    Ok(start.unit())
}

// ---- correct (bar 5) ----

async fn correct(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let _first = started(&fix, case).await?;
    denied(fix.send(0, fix.start(0, &(case.bad)(names)?)?).await?, &case.bad_cause, "the bad start")?;
    let fresh = started(&fix, case).await?;
    denied(fix.send(0, fix.change(0, (case.next_bad)(names, fresh)?)?).await?, &case.next_cause,"the bad change")?;
    let mover = started(&fix, case).await?;
    ok(fix.send(0, fix.change(0, (case.next_good)(names, mover)?)?).await?, "the good change")?;
    denied(fix.send(0, fix.change(0, (case.probe)(names, mover)?)?).await?, &case.probe_cause,"the probe under version 1")
}

#[test]
fn correct_item1_a_unit_starts_in_the_first_state_only_and_moves_by_declared_steps_only() -> Result<(), Failure> {
    run(correct(&item1()))
}

#[test]
fn correct_item1_a_start_stating_no_state_and_every_undeclared_step_are_refused_with_their_codes() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        denied(fix.send(0, fix.start(0, &listing_start(names, None, 5, 10, Vec::new())?)?).await?, &kind_cause(KindRefusal::StateMissing), "a start with no state")?;
        let unit = started(&fix, &item1()).await?;
        ok(fix.send(0, fix.change(0, moving(unit, vec![text(names.state, "sold")?]))?).await?, "open to sold")?;
        denied(fix.send(0, fix.change(0, moving(unit, vec![text(names.state, "withdrawn")?]))?).await?, &step_refused(), "sold to withdrawn, no step")?;
        let other = started(&fix, &item1()).await?;
        ok(fix.send(0, fix.change(0, moving(other, vec![text(names.state, "withdrawn")?]))?).await?, "open to withdrawn")?;
        denied(fix.send(0, fix.change(0, moving(other, vec![text(names.state, "sold")?]))?).await?, &step_refused(), "withdrawn to sold, no step")?;
        denied(fix.send(0, fix.change(0, moving(other, vec![text(names.state, "open")?]))?).await?, &step_refused(), "withdrawn back to open, no step in version 1")
    })
}

#[test]
fn correct_item2_a_fact_the_kind_does_not_describe_is_refused_and_a_described_one_is_held_to_its_declaration() -> Result<(), Failure> {
    run(correct(&item2()))
}

#[test]
fn correct_item2_a_fact_is_checked_against_its_type_and_its_limits() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let unit = started(&fix, &item2()).await?;
        let change = |asks: Vec<FactAsk>| fix.change(0, moving(unit, asks));
        ok(fix.send(0, change(vec![number(names.price, 7)])?).await?, "a number inside its limits")?;
        denied(fix.send(0, change(vec![number(names.price, 1_000_001)])?).await?, &Cause::Fact(FactRefusal::FactAboveRange), "a number above its most")?;
        denied(fix.send(0, change(vec![number(names.price, -1)])?).await?, &Cause::Fact(FactRefusal::FactBelowRange), "a number below its least")?;
        denied(fix.send(0, change(vec![text(names.price, "seven")?])?).await?, &Cause::Declaration(DeclarationRefusal::ValueTypeMismatch), "a text where a number is declared")?;
        denied(fix.send(0, change(vec![text(names.note, "")?])?).await?, &Cause::Fact(FactRefusal::FactTooShort), "an empty text under a least of one")?;
        denied(fix.send(0, change(vec![text(names.note, "a note of more than twenty characters")?])?).await?, &Cause::Fact(FactRefusal::FactTooLong), "a text over its most")?;
        denied(fix.send(0, change(vec![number(attribute::issue(), 1)])?).await?, &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared), "an attribute the wall never declared")?;
        let stranger = listing_start(names, Some("open"), 5, 10, vec![number(names.stray, 1)])?;
        denied(fix.send(0, fix.start(0, &stranger)?).await?, &kind_cause(KindRefusal::AttributeNotInKind), "a declared fact the kind does not describe, at a start")
    })
}

#[test]
fn correct_item3_a_rule_a_unit_breaks_is_refused_with_the_operators_own_code_and_the_first_in_order_names_the_cause() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let broken = |price: i64, ask: i64| listing_start(names, Some("open"), price, ask, Vec::new());
        ok(fix.send(0, fix.start(0, &broken(5, 10)?)?).await?, "a price below the asking")?;
        denied(fix.send(0, fix.start(0, &broken(10, 10)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a price at the asking")?;
        denied(fix.send(0, fix.start(0, &broken(11, 10)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a price above the asking")?;
        denied(fix.send(0, fix.start(0, &broken(0, 10)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)), "a price under 1")?;
        denied(fix.send(0, fix.start(0, &broken(5, 999)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustDiffer)), "an asking of 999")?;
        denied(fix.send(0, fix.start(0, &broken(20, 10)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "two rules broken: the first declared names the cause")
    })
}

#[test]
fn correct_item3_a_rule_over_the_acts_time_is_judged_on_every_act_of_the_unit() -> Result<(), Failure> {
    run(async {
        let fix = fixture_on(lane().await?, 1, 4_000).await?;
        let names = &fix.names;
        let unit = Starting::of_version(&fix.window_one)?.stating(text(names.state, "open")?);
        ok(fix.send(0, fix.start(0, &unit)?).await?, "a start before the window ends")?;
        let change = |held: &str| -> Result<Command, Failure> { fix.change(0, moving(unit.unit(), vec![text(names.note, held)?])) };
        ok(fix.send(0, change("first")?).await?, "a change before the window ends")?;
        tokio::time::sleep(Duration::from_millis(4_500)).await;
        denied(fix.send(0, change("second")?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a change after the window ended, the same unit")
    })
}

#[test]
fn correct_item3_a_rule_reads_the_facts_the_unit_stands_in_so_a_change_of_one_fact_is_judged_against_the_others() -> Result<(), Failure> {
    run(correct(&item3()))
}

#[test]
fn correct_item4_agent_starts_only_in_its_first_state_and_moves_only_by_its_steps() -> Result<(), Failure> {
    run(correct(&item4()))
}

#[test]
fn correct_item4_an_agent_start_with_no_state_is_refused_and_an_agent_rule_is_judged() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        denied(fix.send(0, fix.start(0, &staff_start(names, None, "Rahim", 30)?)?).await?, &kind_cause(KindRefusal::StateMissing), "an agent with no state")?;
        denied(fix.send(0, fix.start(0, &staff_start(names, Some("active"), "Rahim", 17)?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)), "an agent under 18")?;
        denied(fix.send(0, fix.start(0, &staff_start(names, Some("active"), "Rahim", 30)?.stating(number(names.stray, 1)))?).await?, &kind_cause(KindRefusal::AttributeNotInKind), "an agent stating a fact its kind does not describe")?;
        let unit = started(&fix, &item4()).await?;
        ok(fix.send(0, fix.change(0, moving(unit, vec![text(names.agent_state, "suspended")?]))?).await?, "active to suspended")?;
        ok(fix.send(0, fix.change(0, moving(unit, vec![text(names.agent_state, "active")?]))?).await?, "suspended back to active, a declared step")?;
        denied(fix.send(0, fix.change(0, moving(unit, vec![number(names.age, 12)]))?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)), "a change that makes the agent under 18")
    })
}

// ---- immutable (bar 1) ----

async fn immutable(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let unit = started(&fix, case).await?;
    ok(fix.send(0, fix.change(0, (case.next_good)(names, unit)?)?).await?, "a change")?;
    let before = unit_rows(&fix, 0).await?.len();
    denied(fix.send(0, fix.start(0, &(case.bad)(names)?)?).await?, &case.bad_cause,"a bad start")?;
    let after = unit_rows(&fix, 0).await?.len();
    if before != after {
        return Err(Failure::unequal("the unit rows after a refused start", &before, &after));
    }
    let history = fact_rows(&fix, 0).await?.iter().filter(|row| row.unit() == unit).count();
    support::say!("immutable: item {}: the unit holds {history} fact rows after a start and one change; a change is a new row", case.item);
    let clean = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await?;
    if !clean.findings().is_empty() {
        return Err(Failure::standing("findings of a clean wall", clean.findings()));
    }
    let pool = PgPoolOptions::new().max_connections(2).connect(&fix.lane.url).await?;
    let mut update = Query::update();
    let statement = update
        .table(store::record::fact::FactColumn::Table)
        .value(store::record::fact::FactColumn::Value, Expr::val(Cell::Bytes(b"forged".to_vec()).value()))
        .and_where(Expr::col(store::record::fact::FactColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
    let (sql, values) = statement.build(PostgresQueryBuilder);
    let mut query = sqlx::query(engine::store::Prepared::checked(sql));
    for value in values.0 {
        query = Param::of(value)?.bind(query);
    }
    let done = query.execute(&pool).await?;
    pool.close().await;
    let report = fix.lane.walls.verify(fix.writer(0)?, &Publication::Nothing).await?;
    // The start (commit 6) states a number as well as text, so the forged bytes are no number and its version gives no leaf. The
    // change (commit 7) gives no leaf too when it states a number (item 3); otherwise its leaf is another.
    let refused = engine::refusal::Refusal::Record(RecordRefusal::Unit(base::refusal::Refusal::ValueBytesWrongLength));
    let mut want = vec![Finding::RowRefused { commit: 6, table: SealTable::UnitVersions, refusal: refused.clone() }];
    if case.item == 3 {
        want.push(Finding::RowRefused { commit: 7, table: SealTable::UnitVersions, refusal: refused });
    } else {
        want.push(Finding::RowChanged { commit: 7, table: SealTable::UnitVersions });
    }
    support::say!("immutable: item {}: forged {} fact rows of the unit around the engine: findings {:?}", case.item, done.rows_affected(), report.findings());
    if done.rows_affected() > 0 && report.findings() == want.as_slice() { Ok(()) } else { Err(Failure::unequal("the count of rows forged and the findings", &("above 0", &want), &(done.rows_affected(), report.findings()))) }
}

#[test]
fn immutable_item1_a_state_fact_changed_around_the_engine_is_named_by_the_seal_and_a_step_is_a_new_row() -> Result<(), Failure> {
    run(immutable(&item1()))
}

#[test]
fn immutable_item2_a_described_fact_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(immutable(&item2()))
}

#[test]
fn immutable_item3_a_fact_a_rule_reads_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(immutable(&item3()))
}

#[test]
fn immutable_item4_an_agents_state_fact_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(immutable(&item4()))
}

// ---- deterministic (bar 2) ----

/// The scenario of a case on wall 0: a good start, a refused one, a good change, a refused change.
fn scenario(fix: &Fix, case: &Case) -> Result<Vec<Command>, Failure> {
    let names = &fix.names;
    let good = (case.good)(names)?;
    let unit = good.unit();
    Ok(vec![
        fix.start(0, &good)?,
        fix.start(0, &(case.bad)(names)?)?,
        fix.change(0, (case.next_good)(names, unit)?)?,
        fix.change(0, (case.next_bad)(names, unit)?)?,
    ])
}

async fn deterministic(case: &Case) -> Result<(), Failure> {
    let fix = fixture(3).await?;
    let list = scenario(&fix, case)?;
    let mut outcomes = vec![fix.world(0)?.founded()?];
    for command in fix.setup.first().ok_or_else(|| Failure::missing("setup of the first wall", &fix.setup))?.iter().chain(&list) {
        outcomes.push(fix.send(0, command.clone()).await??);
    }
    let applied_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
    let refused_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Refused(_) | Outcome::Repeated(_))).count();
    support::say!("deterministic: item {}: {applied_count} acts applied, {refused_count} refused in the first run", case.item);
    let first = image_of(&fix, 0).await?;
    let by = common::recorded(&fix.lane.walls, fix.writer(0)?).await?;
    let second = fix.lane.sharing().await?;
    let again = second.refound(fix.world(0)?, &by, Clock::Replay(outcomes.clone())).await?;
    let mut replayed = vec![fix.world(0)?.founded()?];
    for command in fix.setup.first().ok_or_else(|| Failure::missing("setup of the first wall", &fix.setup))?.iter().chain(&list) {
        replayed.push(again.apply(command.clone()).await?);
    }
    if outcomes != replayed {
        return Err(Failure::unequal("the outcomes of the replay", &outcomes, &replayed));
    }
    let replay_image = common::image(&second.walls, &again).await?;
    if first != replay_image {
        return Err(Failure::unequal("the rows the replay holds", &first, &replay_image));
    }
    // The races reversed must differ: a change before its unit is started is refused, after it is applied, and the two orders leave
    // different rows, so the check can see order.
    let names = &fix.names;
    let start = (case.good)(names)?;
    let changing = (case.next_good)(names, start.unit())?;
    let forward = [fix.start(1, &start)?, fix.change(1, changing.clone())?];
    let backward = [fix.change(2, changing)?, fix.start(2, &start)?];
    let mut forward_names = Vec::new();
    for command in forward {
        forward_names.push(outcome_name(&fix.send(1, command).await??));
    }
    let mut backward_names = Vec::new();
    for command in backward {
        backward_names.push(outcome_name(&fix.send(2, command).await??));
    }
    let facts_forward = fact_rows(&fix, 1).await?.iter().filter(|row| row.unit() == start.unit()).count();
    let facts_backward = fact_rows(&fix, 2).await?.iter().filter(|row| row.unit() == start.unit()).count();
    support::say!("deterministic: item {}: forward {forward_names:?} leaves {facts_forward} fact rows, reversed {backward_names:?} leaves {facts_backward}", case.item);
    if forward_names == ["applied", "applied"] && backward_names == ["refused", "applied"] && facts_forward > facts_backward { Ok(()) } else { Err(Failure::unequal("the forward and the reversed outcomes, and the fact rows each order leaves", &(["applied", "applied"], ["refused", "applied"], "more fact rows forward"), &(forward_names, backward_names, facts_forward, facts_backward))) }
}

#[test]
fn deterministic_item1_a_replay_of_starts_and_steps_gives_the_same_outcomes_and_rows_and_the_reversed_order_differs() -> Result<(), Failure> {
    run(deterministic(&item1()))
}

#[test]
fn deterministic_item2_a_replay_of_described_and_undescribed_facts_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(deterministic(&item2()))
}

#[test]
fn deterministic_item3_a_replay_of_acts_judged_by_rules_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(deterministic(&item3()))
}

#[test]
fn deterministic_item4_a_replay_of_an_agents_start_and_steps_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(deterministic(&item4()))
}

// ---- ssot (bar 3) ----

/// A kind's rules, steps and facts are held once, in the version the project declared and each wall carried: a wall that moves to
/// version 2 judges by it with no unit row touched, and a unit keeps the version it was started under.
async fn ssot(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let unit = started(&fix, case).await?;
    ok(fix.send(0, fix.change(0, (case.next_good)(names, unit)?)?).await?, "the good change")?;
    denied(fix.send(0, fix.change(0, (case.probe)(names, unit)?)?).await?, &case.probe_cause,"the probe under version 1")?;
    let before = unit_rows(&fix, 0).await?;
    fix.upgrade(0, case.kind).await?;
    ok(fix.send(0, fix.change(0, (case.probe)(names, unit)?)?).await?, "the probe under version 2, the one declaration changed")?;
    let after = unit_rows(&fix, 0).await?;
    let held = after.iter().find(|row| row.unit() == unit).map(|row| (row.under().name().to_owned(), row.under().version()));
    support::say!("ssot: item {}: the unit row holds {held:?} after the wall moved to version 2; unit rows before {} after {}", case.item, before.len(), after.len());
    if before == after && held == Some((case.kind.to_owned(), 1)) { Ok(()) } else { Err(Failure::unequal("the unit rows and the unit's kind and version after the move", &(before, (case.kind, 1_i32)), &(after, held))) }
}

#[test]
fn ssot_item1_the_first_state_and_the_steps_are_one_declaration_and_a_move_to_the_next_version_touches_no_unit_row() -> Result<(), Failure> {
    run(ssot(&item1()))
}

#[test]
fn ssot_item2_the_facts_a_kind_describes_are_one_declaration_and_a_move_to_the_next_version_touches_no_unit_row() -> Result<(), Failure> {
    run(ssot(&item2()))
}

#[test]
fn ssot_item3_the_rules_are_one_declaration_and_a_move_to_the_next_version_touches_no_unit_row() -> Result<(), Failure> {
    run(ssot(&item3()))
}

#[test]
fn ssot_item4_an_agents_state_steps_are_one_declaration_and_a_move_to_the_next_version_touches_no_unit_row() -> Result<(), Failure> {
    run(ssot(&item4()))
}

// ---- connected (bar 4) ----

async fn connected(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let unit = started(&fix, case).await?;
    let units = unit_rows(&fix, 0).await?;
    let held = units.iter().find(|row| row.unit() == unit).map(|row| (row.under().name().to_owned(), row.under().version())).ok_or_else(|| Failure::missing("unit row of the unit", &unit))?;
    if held != (case.kind.to_owned(), 1) {
        return Err(Failure::unequal("the kind and version the unit holds", &(case.kind, 1), &held));
    }
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&fix.lane.walls, fix.writer(0)?, store::action::fact::Column::Table).await?;
    let [_act, _project, _name, _version, class_attribute, _body] = support::project::carried_attributes()?;
    let mut classes = Vec::new();
    for fact in facts.iter().filter(|fact| fact.fact().attribute() == class_attribute) {
        classes.push(i64::from_be_bytes(<[u8; 8]>::try_from(fact.fact().value().encode().as_slice())?));
    }
    support::say!("connected: item {}: the unit row holds {held:?}; the wall's acts carry kind classes {classes:?}, the class of the unit's kind is {}", case.item, case.class.number());
    if !classes.contains(&case.class.number()) {
        return Err(Failure::missing("act that carries a version of the kind's class", &classes).within(&case.class.number()));
    }
    denied(fix.send(0, fix.change(0, (case.next_good)(names, attribute::issue())?)?).await?, &Cause::of_record(RecordRefusal::UnitUnknown), "a change of a unit that was never started")?;
    let stranger = unheld_start(names)?;
    denied(fix.send(0, fix.start(0, &stranger)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a start of a kind the wall does not hold")?;
    let above = (case.above)(names)?;
    denied(fix.send(0, fix.start(0, &above)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a start of a version the wall never took")?;
    let rows_now = unit_rows(&fix, 0).await?.len();
    if rows_now == units.len() { Ok(()) } else { Err(Failure::unequal("the unit rows after three refused acts", &units.len(), &rows_now)) }
}

#[test]
fn connected_item1_a_unit_holds_its_kind_and_version_in_its_start_row_and_a_start_of_a_kind_not_held_is_refused() -> Result<(), Failure> {
    run(connected(&item1()))
}

#[test]
fn connected_item2_a_unit_whose_facts_are_judged_by_its_kind_holds_that_kind_and_a_change_of_no_unit_is_refused() -> Result<(), Failure> {
    run(connected(&item2()))
}

#[test]
fn connected_item3_a_unit_whose_rules_are_judged_holds_the_kind_that_declares_them() -> Result<(), Failure> {
    run(connected(&item3()))
}

#[test]
fn connected_item4_an_agent_unit_holds_its_agent_kind_and_version_in_its_start_row() -> Result<(), Failure> {
    run(connected(&item4()))
}

// ---- enforced (bar 6) ----

async fn enforced(case: &Case) -> Result<(), Failure> {
    let fix = fixture(2).await?;
    let names = &fix.names;
    let units_before = unit_rows(&fix, 0).await?.len();
    denied(fix.send(0, fix.start(0, &(case.bad)(names)?)?).await?, &case.bad_cause,"the bad start, through the one door")?;
    // An act signed by the origin of another wall does not reach this wall's door: the claim fails its trigger's proof.
    let foreign = fix.start(1, &(case.good)(names)?)?;
    match fix.send(0, foreign).await? {
        Ok(Outcome::Unproven(_)) | Err(_) => {}
        other => return Err(Failure::unequal("the outcome of an act proven by another wall's origin", "Unproven or an error", &other)),
    }
    // A start of a version above the one in force is refused: only what the wall carried is judged.
    let above = (case.above)(names)?;
    denied(fix.send(0, fix.start(0, &above)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a version the wall never took")?;
    let units_after = unit_rows(&fix, 0).await?.len();
    support::say!("enforced: item {}: three entries refused, unit rows {units_before} before and {units_after} after", case.item);
    if units_before == units_after { Ok(()) } else { Err(Failure::unequal("the unit rows after three refused entries", &units_before, &units_after)) }
}

#[test]
fn enforced_item1_a_start_in_a_later_state_is_refused_at_the_one_door_and_writes_no_unit() -> Result<(), Failure> {
    run(enforced(&item1()))
}

#[test]
fn enforced_item2_a_start_stating_an_undescribed_fact_is_refused_at_the_one_door_and_writes_no_unit() -> Result<(), Failure> {
    run(enforced(&item2()))
}

#[test]
fn enforced_item3_a_start_breaking_a_rule_is_refused_at_the_one_door_and_writes_no_unit() -> Result<(), Failure> {
    run(enforced(&item3()))
}

#[test]
fn enforced_item4_an_agent_start_in_a_later_state_is_refused_at_the_one_door_and_writes_no_unit() -> Result<(), Failure> {
    run(enforced(&item4()))
}

// ---- atomic (bar 7) ----

async fn atomic(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let (good, bad) = ((case.good)(names)?, (case.bad)(names)?);
    let both = fix.world(0)?.command("two starts", Vec::new())?.starting(good.clone()).starting(bad);
    let units = unit_rows(&fix, 0).await?.len();
    let facts = fact_rows(&fix, 0).await?.len();
    denied(fix.send(0, both).await?, &case.bad_cause,"a good start and a bad one in one act")?;
    if unit_rows(&fix, 0).await?.len() != units || fact_rows(&fix, 0).await?.len() != facts {
        return Err(Failure::unequal("the unit and fact rows after a refused act that held a good start", &(units, facts), &(unit_rows(&fix, 0).await?.len(), fact_rows(&fix, 0).await?.len())));
    }
    ok(fix.send(0, fix.start(0, &good)?).await?, "the good start alone, whose id the refused act held")?;
    let (first, second) = (started(&fix, case).await?, started(&fix, case).await?);
    let facts_two = fact_rows(&fix, 0).await?.len();
    let changes = fix.world(0)?.command("two changes", Vec::new())?.changing((case.next_good)(names, first)?).changing((case.next_bad)(names, second)?);
    denied(fix.send(0, changes).await?, &case.next_cause,"a good change and a bad one in one act")?;
    if fact_rows(&fix, 0).await?.len() != facts_two {
        return Err(Failure::unequal("the fact rows after a refused act that held a good change", &facts_two, &fact_rows(&fix, 0).await?.len()));
    }
    ok(fix.send(0, fix.change(0, (case.next_good)(names, first)?)?).await?, "the good change alone, its unit unmoved by the refused act")
}

#[test]
fn atomic_item1_a_start_in_a_later_state_beside_a_good_start_leaves_neither_and_a_step_not_declared_leaves_the_other_step_unmoved() -> Result<(), Failure> {
    run(atomic(&item1()))
}

#[test]
fn atomic_item2_an_undescribed_fact_beside_a_good_start_leaves_neither() -> Result<(), Failure> {
    run(atomic(&item2()))
}

#[test]
fn atomic_item3_a_broken_rule_beside_a_good_start_leaves_neither() -> Result<(), Failure> {
    run(atomic(&item3()))
}

#[test]
fn atomic_item4_an_agent_start_in_a_later_state_beside_a_good_start_leaves_neither() -> Result<(), Failure> {
    run(atomic(&item4()))
}

// ---- isolated (bar 8) ----

async fn isolated(case: &Case) -> Result<(), Failure> {
    let fix = fixture(2).await?;
    let names = &fix.names;
    let stranger = (case.good)(names)?;
    ok(fix.send(1, fix.start(1, &stranger)?).await?, "wall B starts a unit")?;
    let before = image_of(&fix, 1).await?;
    let unit = started(&fix, case).await?;
    denied(fix.send(0, fix.start(0, &(case.bad)(names)?)?).await?, &case.bad_cause,"wall A refuses a bad start")?;
    ok(fix.send(0, fix.change(0, (case.next_good)(names, unit)?)?).await?, "wall A changes its unit")?;
    denied(fix.send(0, fix.change(0, (case.next_good)(names, stranger.unit())?)?).await?, &Cause::of_record(RecordRefusal::UnitUnknown), "wall A changes a unit of wall B")?;
    let after = image_of(&fix, 1).await?;
    if before == after { Ok(()) } else { Err(Failure::unequal("wall B's record after the acts of wall A", &before, &after)) }
}

#[test]
fn isolated_item1_the_starts_and_steps_of_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(isolated(&item1()))
}

#[test]
fn isolated_item2_the_facts_of_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(isolated(&item2()))
}

#[test]
fn isolated_item3_the_rules_judged_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(isolated(&item3()))
}

#[test]
fn isolated_item4_an_agent_of_one_wall_leaves_another_walls_record_unchanged() -> Result<(), Failure> {
    run(isolated(&item4()))
}

// ---- concurrent (bar 9) ----

/// Twenty rounds, two callers behind a barrier on one unit of one wall: the good change and the bad one each get their one outcome
/// whatever the order, and when the kind lets two acts race, exactly one of the two wins.
async fn concurrent(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let mut raced = 0_usize;
    for round in 1..=20_usize {
        let unit = started(&fix, case).await?;
        let barrier = Arc::new(Barrier::new(2));
        let (good, bad) = (fix.change(0, (case.next_good)(names, unit)?)?, fix.change(0, (case.next_bad)(names, unit)?)?);
        let mut tasks = Vec::new();
        for command in [good, bad] {
            let (writer, barrier) = (fix.writer(0)?.clone(), Arc::clone(&barrier));
            tasks.push(tokio::spawn(async move {
                let _wait = barrier.wait().await;
                writer.apply(command).await
            }));
        }
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await?);
        }
        let [good_result, bad_result] = <[_; 2]>::try_from(results).map_err(|answers: Vec<_>| Failure::unequal("the answers of two callers", &2_i32, &answers))?;
        ok(good_result, &format!("round {round}: the good change"))?;
        denied(bad_result, &case.next_cause,&format!("round {round}: the bad change"))?;
        if let Some(pair) = &case.racers {
            let rival = started(&fix, case).await?;
            let (left, right) = ((pair.left)(names, rival)?, (pair.right)(names, rival)?);
            let barrier = Arc::new(Barrier::new(2));
            let mut tasks = Vec::new();
            for changing in [left, right] {
                let (writer, barrier, command) = (fix.writer(0)?.clone(), Arc::clone(&barrier), fix.change(0, changing)?);
                tasks.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    writer.apply(command).await
                }));
            }
            let mut wins = 0_usize;
            let mut losses = 0_usize;
            for task in tasks {
                match task.await? {
                    Ok(Outcome::Applied(_)) => wins = wins.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    Ok(Outcome::Refused(done)) if done.cause() == case.racers_cause => losses = losses.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    Ok(Outcome::Repeated(done)) if done.cause() == case.racers_cause => losses = losses.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?,
                    other => return Err(Failure::unrefused(&case.racers_cause, &other).within("a racer that did not apply").within(&round)),
                }
            }
            if wins != 1 || losses != 1 {
                return Err(Failure::unequal("the racers applied and refused", &(1, 1), &(wins, losses)).within(&round));
            }
            raced = raced.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?;
        }
    }
    support::say!("concurrent: item {}: 20 rounds of a good and a bad change on one unit, {raced} rounds of two racing changes, no deadlock and no second outcome", case.item);
    Ok(())
}

#[test]
fn concurrent_item1_two_steps_from_one_state_race_in_twenty_rounds_and_exactly_one_applies() -> Result<(), Failure> {
    run(concurrent(&item1()))
}

#[test]
fn concurrent_item2_a_described_fact_and_an_undescribed_one_race_in_twenty_rounds_with_one_outcome_each() -> Result<(), Failure> {
    run(concurrent(&item2()))
}

#[test]
fn concurrent_item3_a_price_and_an_asking_race_under_one_rule_in_twenty_rounds_and_exactly_one_applies() -> Result<(), Failure> {
    run(concurrent(&item3()))
}

#[test]
fn concurrent_item4_a_declared_step_and_an_undeclared_one_race_in_twenty_rounds_with_one_outcome_each() -> Result<(), Failure> {
    run(concurrent(&item4()))
}

// ---- audited (bar 10) ----

async fn audited(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let (names, world, writer) = (&fix.names, fix.world(0)?, fix.writer(0)?);
    let unit = (case.good)(names)?;
    let mut acts: Vec<(Uuid, Recorded<Cause>, &str)> = Vec::new();
    let done = applied(fix.send(0, fix.start(0, &unit)?).await?, "the good start")?;
    acts.push((done.transaction(), Recorded::Applied, "applied start"));
    let first = match fix.send(0, fix.start(0, &(case.bad)(names)?)?).await? {
        Ok(Outcome::Refused(done)) if done.cause() == case.bad_cause => done.transaction(),
        other => return Err(Failure::unrefused(&case.bad_cause, &other).within("the bad start")),
    };
    acts.push((first, Recorded::Refused(case.bad_cause.clone()), "refused start"));
    let second = match fix.send(0, fix.change(0, (case.next_bad)(names, unit.unit())?)?).await? {
        Ok(Outcome::Refused(done)) if done.cause() == case.next_cause => done.transaction(),
        other => return Err(Failure::unrefused(&case.next_cause, &other).within("the bad change")),
    };
    acts.push((second, Recorded::Refused(case.next_cause.clone()), "refused change"));
    let headers: Vec<transaction::Header<Cause, Read>> = rows(&fix.lane.walls, writer, store::transaction::Column::Table).await?;
    let held = triggers(&fix.lane.walls, writer).await?;
    for (id, outcome, what) in acts {
        let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| Failure::missing("transaction row of the act", &(what, id)))?;
        let trigger = trigger_of(&fix.lane.walls, writer, id).await?;
        let own_trigger = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger row of the act", &(what, trigger)))?;
        support::say!("audited: item {}: {what}: outcome {:?}, reason {:?}, agent {}", case.item, header.outcome(), header.reason(), own_trigger.agent());
        if header.outcome() != outcome {
            return Err(Failure::unequal("the outcome the record holds", &outcome, &header.outcome()).within(what));
        }
        if own_trigger.agent() != world.agent || header.reason().is_empty() {
            return Err(Failure::unequal("the agent and the reason the record holds", &(world.agent, "a reason"), &(own_trigger.agent(), header.reason())).within(what));
        }
    }
    Ok(())
}

#[test]
fn audited_item1_a_refused_start_and_a_refused_step_are_recorded_with_their_cause_their_agent_and_their_reason() -> Result<(), Failure> {
    run(audited(&item1()))
}

#[test]
fn audited_item2_a_refused_fact_is_recorded_with_its_cause_its_agent_and_its_reason() -> Result<(), Failure> {
    run(audited(&item2()))
}

#[test]
fn audited_item3_a_refused_rule_is_recorded_with_its_operator_code_its_agent_and_its_reason() -> Result<(), Failure> {
    run(audited(&item3()))
}

#[test]
fn audited_item4_a_refused_agent_start_and_step_are_recorded_with_their_cause_their_agent_and_their_reason() -> Result<(), Failure> {
    run(audited(&item4()))
}

// ---- private (bar 15) ----

/// A fact its kind marks sensitive is stored as ciphertext under its own key (brief.md promise 11). The check reads the stored fact
/// rows of the unit that stated it and looks for the plain text.
async fn private(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let start = (case.sensitive)(&fix.names)?;
    ok(fix.send(0, fix.start(0, &start)?).await?, "a start stating a sensitive fact")?;
    let facts = fact_rows(&fix, 0).await?;
    let stored = facts.iter().filter(|row| row.unit() == start.unit()).map(|row| row.value().encode()).collect::<Vec<_>>();
    let plain = stored.iter().any(|bytes| bytes.windows(case.plain.len()).any(|window| window == case.plain.as_bytes()));
    support::say!("private: item {}: {} stored fact values of the unit, the plain text of a sensitive fact among them: {plain}", case.item, stored.len());
    if plain { Err(Failure::standing("sensitive facts stored as plain text", &[case.plain])) } else { Ok(()) }
}

#[test]
fn private_item1_a_state_kind_marks_every_fact_and_a_sensitive_fact_of_the_unit_is_stored_as_ciphertext() -> Result<(), Failure> {
    run(private(&item1()))
}

#[test]
fn private_item2_a_described_fact_marked_sensitive_is_stored_as_ciphertext() -> Result<(), Failure> {
    run(private(&item2()))
}

#[test]
fn private_item3_a_unit_whose_rules_are_judged_stores_its_sensitive_fact_as_ciphertext() -> Result<(), Failure> {
    run(private(&item3()))
}

#[test]
fn private_item4_an_agents_sensitive_name_is_stored_as_ciphertext() -> Result<(), Failure> {
    run(private(&item4()))
}

// ---- load (bar 14) ----

/// What runs on this machine: 10,000 good starts in acts of 166 by 8 callers, then 500 refused starts one act each, each timed.
/// The box job (10 companies, 200,000 units, `--cpus=2 --memory=1g`) is not run.
async fn load(case: &Case) -> Result<(), Failure> {
    const CALLERS: usize = 8;
    const UNITS: usize = 10_000;
    const REFUSED: usize = 500;
    let fix = Arc::new(fixture_on(lane_of(8).await?, 1, 60_000).await?);
    let per_act = transaction::ceiling::FACTS.checked_div(case.facts_per_start).ok_or_else(|| Failure::missing("fact of a start, by which the starts of an act are counted,", &case.facts_per_start))?;
    let acts = UNITS.div_ceil(per_act);
    let made = Instant::now();
    let mut callers = Vec::new();
    for caller in 0..CALLERS {
        let fix = Arc::clone(&fix);
        let good = case.good;
        callers.push(tokio::spawn(async move {
            let mut each = caller;
            while each < acts {
                let here = per_act.min(each.checked_mul(per_act).and_then(|before| UNITS.checked_sub(before)).ok_or_else(|| Failure::overflow("the units left for an act"))?);
                let mut command = fix.world(0)?.command("starts units", Vec::new())?;
                for _unit in 0..here {
                    command = command.starting(good(&fix.names)?);
                }
                ok(fix.send(0, command).await?, "an act of starts")?;
                each = each.checked_add(CALLERS).ok_or_else(|| Failure::overflow("a count of the check"))?;
            }
            Ok::<(), Failure>(())
        }));
    }
    for caller in callers {
        caller.await??;
    }
    let started_ms = made.elapsed().as_millis().max(1);
    support::say!("load: item {}: {UNITS} good starts in {acts} acts by {CALLERS} callers: {started_ms} ms, {} units a second", case.item, u128::try_from(UNITS)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(started_ms)).ok_or_else(|| Failure::overflow("the rate a second"))?);
    let mut slowest = 0_u128;
    let began = Instant::now();
    for _each in 0..REFUSED {
        let one = Instant::now();
        denied(fix.send(0, fix.start(0, &(case.bad)(&fix.names)?)?).await?, &case.bad_cause,"a refused start")?;
        slowest = slowest.max(one.elapsed().as_millis());
    }
    let total = began.elapsed().as_millis().max(1);
    support::say!("load: item {}: {REFUSED} refused starts one act each: {total} ms, {} a second, the slowest {slowest} ms", case.item, u128::try_from(REFUSED)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(total)).ok_or_else(|| Failure::overflow("the rate a second"))?);
    Ok(())
}

#[test]
fn load_item1_ten_thousand_starts_in_a_first_state_and_five_hundred_refused_starts_run_locally() -> Result<(), Failure> {
    run(load(&item1()))
}

#[test]
fn load_item2_ten_thousand_starts_of_described_facts_and_five_hundred_refused_starts_run_locally() -> Result<(), Failure> {
    run(load(&item2()))
}

#[test]
fn load_item3_ten_thousand_starts_judged_by_rules_and_five_hundred_refused_starts_run_locally() -> Result<(), Failure> {
    run(load(&item3()))
}

#[test]
fn load_item4_ten_thousand_agent_starts_and_five_hundred_refused_starts_run_locally() -> Result<(), Failure> {
    run(load(&item4()))
}

// ---- compile proof (bar 11) ----

#[test]
fn compile_proof_item1_each_program_of_the_first_state_and_the_steps_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs(1, &[
        "unit/kind-entity-without-its-first-state.rs",
        "unit/kind-entity-made-with-its-first-state-compiles.rs",
        "unit/unit-without-its-kind.rs",
        "unit/unit-realized-by-its-kind-compiles.rs",
        "engine/a-start-takes-its-kind-when-it-is-made.rs",
        "engine/a-kinded-is-made-only-by-its-constructor.rs",
        "engine/start-names-no-kind.rs",
        "engine/a-start-and-a-change-state-facts-compiles.rs",
    ])
}

#[test]
fn compile_proof_item2_each_program_of_the_facts_a_kind_describes_and_their_limits_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs(2, &[
        "unit/kind-entity-fact-without-its-mark.rs",
        "unit/kind-entity-without-its-parts.rs",
        "unit/agent-fact-without-its-mark.rs",
        "unit/agent-fact-with-its-mark-compiles.rs",
        "engine/checked-fact-is-made-only-by-the-declaration-check.rs",
        "engine/checked-fact-is-not-converted-from-a-fact.rs",
        "engine/checked-fact-made-by-the-declaration-check-compiles.rs",
        "engine/stated-limits-of-their-type-compile.rs",
        "engine/stated-number-has-its-most.rs",
        "engine/stated-text-has-its-format.rs",
    ])
}

#[test]
fn compile_proof_item3_each_program_of_the_generic_operators_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs(3, &[
        "unit/entity-rule-as-a-bare-comparison.rs",
        "unit/entity-rule-with-an-operator-outside-the-set.rs",
        "unit/entity-rule-declared-by-the-operators-compiles.rs",
        "operators/operator-set-is-closed.rs",
        "operators/operator-set-matched-whole-compiles.rs",
        "operators/operator-rule-built-without-its-declaration.rs",
        "operators/operator-rule-declared-compiles.rs",
        "operators/operator-order-on-a-flag.rs",
        "operators/operator-equal-of-two-types.rs",
        "operators/operator-outcome-matched-whole-compiles.rs",
    ])
}

#[test]
fn compile_proof_item4_each_program_of_agent_and_its_state_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs(4, &[
        "unit/agent-without-its-parts.rs",
        "unit/agent-of-a-person-is-no-kind-of-its-own.rs",
        "unit/agent-fact-without-its-mark.rs",
        "unit/agent-fact-with-its-mark-compiles.rs",
        "unit/agent-types-are-send-and-sync-compiles.rs",
        "own/agent-without-its-state.rs",
        "own/agent-made-with-its-state-compiles.rs",
        "own/held-matched-without-agent.rs",
        "own/held-matched-with-agent-compiles.rs",
    ])
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(held)?, Stance::Assert))
}


impl Writers for Fix {
    fn writer(&self, wall: usize) -> Result<&Writer, Failure> {
        self.walls.get(wall).map(|(_world, writer)| writer).ok_or_else(|| Failure::missing("wall at this place", &wall))
    }
}
