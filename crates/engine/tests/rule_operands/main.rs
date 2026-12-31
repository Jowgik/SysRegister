//! The four rule operands, each held to the fifteen bars of design/core-rules.md by its own tests, named by their bar
//! (`immutable_`, `deterministic_`, `ssot_`, `connected_`, `correct_`, `enforced_`, `atomic_`, `isolated_`, `concurrent_`,
//! `audited_`, `compile_proof_`, `load_`, `private_`; compatibility is N/A before a first release and mutant is out by the
//! founder's word). docs/research/rule-operands.md is the design. Through the writer, Postgres and the replay: a conditional rule
//! and presence (G03, `g03`), and the fail-closed answer of a rule that reads an act or a holding the writer does not yet pass
//! (G16 `g16` and G02 `g02`). The series number (G18) is judged at the door the writer calls for a node, `Membership::judged`,
//! with no database. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

mod common;
mod proof;

use unit::records::Stateful;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use common::{Lane, World, applied, denied, lane, lane_of, ok, refused, rows, run, trigger_of, triggers};
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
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
use support::failure::Failure;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::Instant;
use store::stored::Cell;
use tokio::sync::Barrier;
use transaction::outcome::Outcome as Recorded;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Class, Shelf, Version};
pub(crate) use fixture::shared::{number, outcome_name};
pub(crate) use fixture::carry::carry;
use fixture::lane::Writers;
// ---- the names, the kinds and the wall every check uses ----

/// The attributes the kinds describe, a stray one no kind describes, and the measure the credit kind reads.
#[derive(Debug, Clone)]
struct Names {
    state: Uuid,
    at: Uuid,
    reason: Uuid,
    secret: Uuid,
    stray: Uuid,
    request: Uuid,
    limit: Uuid,
    measure: Uuid,
}

impl Names {
    fn new() -> Self {
        Self {
            state: attribute::issue(),
            at: attribute::issue(),
            reason: attribute::issue(),
            secret: attribute::issue(),
            stray: attribute::issue(),
            request: attribute::issue(),
            limit: attribute::issue(),
            measure: base::id::issue(),
        }
    }
}

fn text_of(attribute: Uuid) -> Operand {
    Operand::Fact { holder: Holder::Unit, attribute, fact_type: FactType::Text }
}

fn present(attribute: Uuid) -> Operand {
    Operand::Present { holder: Holder::Unit, attribute }
}

/// The ticket kind (G03): a state `open` with a step to `cancelled`; a cancelled ticket states when (`at`), and a reason and a time are
/// stated together or not at all. Version 2 adds the step back to `open`.
fn ticket(names: &Names, second: bool) -> Result<Entity, Failure> {
    let cancelled = Guard::declared(text_of(names.state), Operator::Equal, Operand::Constant(FactValue::text("cancelled").map(Value::fact)?))?;
    let required = Guard::declared(Operand::Check(Box::new(cancelled)), Operator::Implies, present(names.at))?;
    let together = Guard::declared(present(names.reason), Operator::Equal, present(names.at))?;
    let mut kind = Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "cancelled"))
        .and_then(|entity| entity.with(names.at, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.reason, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.secret, Sensitivity::Sensitive))
        .and_then(|entity| entity.ruled(required))
        .and_then(|entity| entity.ruled(together))?;
    if second {
        kind = kind.then("cancelled", "open")?;
    }
    Ok(kind)
}

/// The approval kind (G16): the agent of the act differs from the agent of the act that last asserted the request.
fn approval(names: &Names) -> Result<Entity, Failure> {
    let differs = Guard::declared(Operand::ActAgent, Operator::NotEqual, Operand::AgentOfEarlier { holder: Holder::Unit, attribute: names.request })?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.request, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(differs))?)
}

/// The credit kind (G02): what the unit holds in the measure is at most its limit.
fn credit(names: &Names) -> Result<Entity, Failure> {
    let within = Guard::declared(
        Operand::Holding { holder: Holder::Unit, measure: names.measure },
        Operator::LessThanOrEqual,
        Operand::Fact { holder: Holder::Unit, attribute: names.limit, fact_type: FactType::Amount },
    )?;
    Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.limit, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(within))?)
}

/// A wall of units under the kinds, and the project that declared them: the commands that built the wall are kept, so a replay
/// builds it the same.
struct Fix {
    lane: Lane,
    names: Names,
    project: Uuid,
    walls: Vec<(World, Writer)>,
    setup: Vec<Vec<Command>>,
    setup_outcomes: Vec<Vec<Outcome>>,
    ticket_two: Version<Entity>,
    /// The project's declaring act of the second version of the ticket kind, as its wall sealed it.
    ticket_two_sealed: engine::kind_rules::declaring::Declaring,
    /// The proof that the declarations every wall of the fixture holds stand for every attribute the kinds name.
    declarations: Vec<FactDeclaration>,
}

/// The fact declarations every wall of the fixture holds beside the state attribute its founding declares: the attributes the kinds name.
fn declarations(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
    let numbers = StatedLimits::number(0, 1_000_000);
    let amounts = StatedLimits::amount(0, 1_000_000);
    let short = StatedLimits::text(1, 20, engine::declaration::format::every());
    let words = World::any_text();
    let declared: Vec<FactDeclaration> = [(names.state, &words), (names.at, &numbers), (names.stray, &numbers), (names.limit, &amounts), (names.reason, &short), (names.secret, &words), (names.request, &words)]
        .into_iter()
        .map(|(attribute, limits)| FactDeclaration::parse(&attribute.to_string(), limits))
        .collect::<Result<_, _>>()?;
    Ok(declared)
}

impl Fix {
    fn world(&self, wall: usize) -> Result<&World, Failure> {
        self.walls.get(wall).map(|(world, _writer)| world).ok_or_else(|| Failure::missing("wall at this place", &wall))
    }

    /// Move wall `wall` to version 2 of `kind`, the project's declared one.
    async fn upgrade(&self, wall: usize, kind: &str) -> Result<(), Failure> {
        let command = match kind {
            "ticket" => carry(self.world(wall)?, &engine::kind_rules::carried::Carried::moved(self.project, &self.ticket_two, self.ticket_two_sealed.clone(), &self.declarations)?)?,
            other => return Err(Failure::missing("second version of this kind", other)),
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

/// A project and `count` walls on `lane`, each wall on version 1 of ticket, approval and credit.
async fn fixture_on(lane: Lane, count: usize) -> Result<Fix, Failure> {
    let names = Names::new();
    let mut projected = World::generic();
    projected.attribute = names.state;
    let (pworld, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
    let standing = declarations(&names)?;
    let mut project_declares = pworld.declaring("declares what the kinds name")?;
    for declaration in declarations(&names)?.into_iter().skip(1) {
        project_declares = project_declares.declaring(Declare::Fact(declaration));
    }
    ok(pwriter.apply(Command::from(project_declares)).await, "the project declares the attributes its kinds name")?;
    let (shelf, ticket_one) = Shelf::<Entity>::of(pwriter.wall()).declared("ticket", ticket(&names, false)?)?;
    let (_shelf, ticket_two) = shelf.declared("ticket", ticket(&names, true)?)?;
    let (_shelf, approval_one) = Shelf::<Entity>::of(pwriter.wall()).declared("approval", approval(&names)?)?;
    let (_shelf, credit_one) = Shelf::<Entity>::of(pwriter.wall()).declared("credit", credit(&names)?)?;
    let mut sealed = Vec::new();
    for version in [&ticket_one, &ticket_two, &approval_one, &credit_one] {
        let act = applied(pwriter.apply(carry(&pworld, &defines.defines(version, &standing)?)?).await, "the project declares a version")?.transaction();
        sealed.push(support::declared_by(&lane.walls, &pwriter, act, &common::sealer_of(pwriter.wall())).await?);
    }
    let [ticket_one_sealed, ticket_two_sealed, approval_one_sealed, credit_one_sealed]: [engine::kind_rules::declaring::Declaring; 4] = sealed.try_into().map_err(|other: Vec<engine::kind_rules::declaring::Declaring>| Failure::unequal("the versions declared", &4_i32, &other.len()))?;
    let mut walls = Vec::new();
    let mut setup = Vec::new();
    let mut setup_outcomes = Vec::new();
    for _each in 0..count {
        let mut world = World::generic();
        world.attribute = names.state;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let words = World::any_text();
        let numbers = StatedLimits::number(0, 1_000_000);
        let amounts = StatedLimits::amount(0, 1_000_000);
        let short = StatedLimits::text(1, 20, engine::declaration::format::every());
        let declare = |attribute: Uuid, limits: &StatedLimits| FactDeclaration::parse(&attribute.to_string(), limits).map(Declare::Fact);
        let declaring = world
            .bootstrap()?
            .declaring(declare(names.at, &numbers)?)
            .declaring(declare(names.stray, &numbers)?)
            .declaring(declare(names.limit, &amounts)?)
            .declaring(declare(names.reason, &short)?)
            .declaring(declare(names.secret, &words)?)
            .declaring(declare(names.request, &words)?);
        let mut commands: Vec<Command> = vec![declaring.into()];
        for (version, held) in [(&ticket_one, &ticket_one_sealed), (&approval_one, &approval_one_sealed), (&credit_one, &credit_one_sealed)] {
            commands.push(carry(&world, &engine::kind_rules::carried::Carried::moved(pwriter.wall(), version, held.clone(), &standing)?)?);
        }
        let mut outcomes = Vec::new();
        for command in &commands {
            outcomes.push(Outcome::Applied(applied(writer.apply(command.clone()).await, "the wall is built")?));
        }
        walls.push((world, writer));
        setup.push(commands);
        setup_outcomes.push(outcomes);
    }
    Ok(Fix { lane, names, project: pwriter.wall(), walls, setup, setup_outcomes, ticket_two, ticket_two_sealed, declarations: standing })
}

async fn fixture(count: usize) -> Result<Fix, Failure> {
    fixture_on(lane().await?, count).await
}

// ---- starts and changes ----

/// The kind version `version` of `kind` as the fixture declares it, which a start is made from (the version a start of that kind names
/// is the typed value, never a name and a number written beside each other).
fn kind_of(names: &Names, kind: &str, version: i64) -> Result<Version<Entity>, Failure> {
    let body = match kind {
        "ticket" => ticket(names, version >= 2)?,
        "approval" => approval(names)?,
        "credit" => credit(names)?,
        other => return Err(Failure::missing("kind of this name", other)),
    };
    unheld_version(kind, version, &body)
}

/// Version `version` of the kind `kind` with `body`, as a project nobody moved a wall to would declare it.
fn unheld_version(kind: &str, version: i64, body: &Entity) -> Result<Version<Entity>, Failure> {
    let mut shelf = Shelf::<Entity>::of(base::id::issue());
    let mut held = None;
    for _each in 0..version {
        let (next, made) = shelf.declared(kind, body.clone())?;
        shelf = next;
        held = Some(made);
    }
    held.ok_or_else(|| Failure::missing("version of this number", &version))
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

/// Two changes of one unit that race under one rule: each holds the kind's rules against the unit as `start` makes it, and each breaks
/// a rule against the state the other leaves, so exactly one applies.
struct Racers {
    start: fn(&Names) -> Result<Starting, Failure>,
    left: fn(&Names, Uuid) -> Result<Changing, Failure>,
    right: fn(&Names, Uuid) -> Result<Changing, Failure>,
}

/// One item: a good start and a bad one with the cause it is refused with, a good change and a bad one, a change the version 1 of
/// the kind refuses and the version 2 allows, a sensitive fact, and, when the kind's rules can make two acts race, the race.
struct Case {
    item: &'static str,
    kind: &'static str,
    class: Class,
    good: fn(&Names) -> Result<Starting, Failure>,
    bad: fn(&Names) -> Result<Starting, Failure>,
    bad_cause: Cause,
    next_good: fn(&Names, Uuid) -> Result<Changing, Failure>,
    next_bad: fn(&Names, Uuid) -> Result<Changing, Failure>,
    next_cause: Cause,
    probe: fn(&Names, Uuid) -> Result<Changing, Failure>,
    probe_cause: Cause,
    racers: Racers,
    racers_cause: Cause,
    sensitive: fn(&Names) -> Result<Starting, Failure>,
    plain: &'static str,
}
/// A start of a ticket in `state`, with more facts.
fn ticket_start(names: &Names, state: &str, more: Vec<FactAsk>) -> Result<Starting, Failure> {
    let mut start = Starting::of_version(&kind_of(names, "ticket", 1)?)?.stating(text(names.state, state)?);
    for fact in more {
        start = start.stating(fact);
    }
    Ok(start)
}

/// G03 as the case the bars run over: a good start of an open ticket, a bad start that states a reason without a time (JG1300), a
/// good change that cancels it with its time and reason, a bad change that cancels it with a reason and no time (JG1332), the step
/// back to open that version 1 refuses and version 2 allows, and the race: an open ticket with its time and reason, which one caller
/// cancels and the other takes the time and the reason back from; whichever comes second leaves a cancelled ticket with no time (JG1332).
fn g03() -> Case {
    Case {
        item: "g03",
        kind: "ticket",
        class: Class::Entity,
        good: |n| ticket_start(n, "open", Vec::new()),
        bad: |n| ticket_start(n, "open", vec![text(n.reason, "late")?]),
        bad_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeEqual)),
        next_good: |n, unit| Ok(moving(unit, vec![text(n.state, "cancelled")?, number(n.at, 5), text(n.reason, "late")?])),
        next_bad: |n, unit| Ok(moving(unit, vec![text(n.state, "cancelled")?, text(n.reason, "late")?])),
        next_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustImply)),
        probe: |n, unit| Ok(moving(unit, vec![text(n.state, "open")?])),
        probe_cause: step_refused(),
        racers: Racers {
            start: |n| ticket_start(n, "open", vec![number(n.at, 5), text(n.reason, "late")?]),
            left: |n, unit| Ok(moving(unit, vec![text(n.state, "cancelled")?])),
            right: |n, unit| Ok(moving(unit, vec![FactAsk::new(n.at, FactValue::number(5), Stance::Retract), FactAsk::new(n.reason, FactValue::text("late")?, Stance::Retract)])),
        },
        racers_cause: kind_cause(KindRefusal::Operator(OperatorRefusal::MustImply)),
        sensitive: |n| ticket_start(n, "open", vec![text(n.secret, PLAIN)?]),
        plain: PLAIN,
    }
}

const PLAIN: &str = "plain-secret-xyz";

// ---- reading the record back ----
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
    denied(fix.send(0, fix.start(0, &(case.bad)(names)?)?).await?, &case.bad_cause,"the bad start")?;
    let fresh = started(&fix, case).await?;
    denied(fix.send(0, fix.change(0, (case.next_bad)(names, fresh)?)?).await?, &case.next_cause,"the bad change")?;
    let mover = started(&fix, case).await?;
    ok(fix.send(0, fix.change(0, (case.next_good)(names, mover)?)?).await?, "the good change")?;
    denied(fix.send(0, fix.change(0, (case.probe)(names, mover)?)?).await?, &case.probe_cause,"the probe under version 1")
}

#[test]
fn correct_g03_a_rule_reads_the_facts_the_unit_stands_in_so_a_change_of_one_fact_is_judged_against_the_others() -> Result<(), Failure> {
    run(correct(&g03()))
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
        return Err(Failure::standing("finding of a clean wall", clean.findings()));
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
    // The start (commit 6) states text facts alone, so its version leaf is another; the change (commit 7) states a number as well,
    // and the forged bytes are no number, so its version gives no leaf.
    let want = [
        Finding::RowChanged { commit: 6, table: SealTable::UnitVersions },
        Finding::RowRefused { commit: 7, table: SealTable::UnitVersions, refusal: engine::refusal::Refusal::Record(RecordRefusal::Unit(base::refusal::Refusal::ValueBytesWrongLength)) },
    ];
    support::say!("immutable: item {}: forged {} fact rows of the unit around the engine: findings {:?}", case.item, done.rows_affected(), report.findings());
    if done.rows_affected() > 0 && report.findings() == want { Ok(()) } else { Err(Failure::unequal("the findings after rows forged around the engine", &want, report.findings()).within(&done.rows_affected())) }
}

#[test]
fn immutable_g03_a_fact_a_rule_reads_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(immutable(&g03()))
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
    outcomes.extend(fix.setup_outcomes.first().ok_or_else(|| Failure::missing("outcomes of the first wall", &fix.setup_outcomes))?.iter().cloned());
    for command in &list {
        outcomes.push(fix.send(0, command.clone()).await??);
    }
    let applied_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
    let refused_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Refused(_) | Outcome::Repeated(_))).count();
    support::say!("deterministic: item {}: {applied_count} acts applied, {refused_count} refused in the first run", case.item);
    let first = image_of(&fix, 0).await?;
    let by = common::recorded(&fix.lane.walls, fix.writer(0)?).await?;
    let second = fix.lane.sharing().await.map_err(|failure| failure.within("a second database"))?;
    let again = second.refound(fix.world(0)?, &by, Clock::Replay(outcomes.clone())).await.map_err(|failure| failure.within("the refounding"))?;
    let mut replayed = vec![fix.world(0)?.founded()?];
    for command in fix.setup.first().ok_or_else(|| Failure::missing("commands of the first wall", &fix.setup))?.iter().chain(&list) {
        replayed.push(again.apply(command.clone()).await.map_err(|refusal| Failure::from(refusal).within("the replay of an act"))?);
    }
    if outcomes != replayed {
        return Err(Failure::unequal("the outcomes of the replay", &outcomes, &replayed));
    }
    let replay_image = common::image(&second.walls, &again).await?;
    if first != replay_image {
        return Err(Failure::unequal("the rows of the replay", &first, &replay_image));
    }
    // The races reversed must differ: a change before its unit is started is refused, after it is applied, and the two orders leave
    // different rows, so the check can see order.
    let names = &fix.names;
    let (start, mirror) = ((case.good)(names)?, (case.good)(names)?);
    let forward = [fix.start(1, &start)?, fix.change(1, (case.next_good)(names, start.unit())?)?];
    let backward = [fix.change(2, (case.next_good)(names, mirror.unit())?)?, fix.start(2, &mirror)?];
    let mut forward_names = Vec::new();
    for command in forward {
        forward_names.push(outcome_name(&fix.send(1, command).await??));
    }
    let mut backward_names = Vec::new();
    for command in backward {
        backward_names.push(outcome_name(&fix.send(2, command).await??));
    }
    let facts_forward = fact_rows(&fix, 1).await?.iter().filter(|row| row.unit() == start.unit()).count();
    let facts_backward = fact_rows(&fix, 2).await?.iter().filter(|row| row.unit() == mirror.unit()).count();
    support::say!("deterministic: item {}: forward {forward_names:?} leaves {facts_forward} fact rows, reversed {backward_names:?} leaves {facts_backward}", case.item);
    if forward_names == ["applied", "applied"] && backward_names == ["refused", "applied"] && facts_forward > facts_backward { Ok(()) } else { Err(Failure::unequal("the outcomes and the fact rows of each order", "applied, applied and more rows forward; refused, applied reversed", &((forward_names, facts_forward), (backward_names, facts_backward)))) }
}

#[test]
fn deterministic_g03_a_replay_of_acts_judged_by_rules_gives_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(deterministic(&g03()))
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
    if before == after && held == Some((case.kind.to_owned(), 1)) { Ok(()) } else { Err(Failure::unequal("the unit rows the move leaves, and the kind the unit holds", &(&before, (case.kind, 1_i32)), &(&after, held))) }
}

#[test]
fn ssot_g03_the_rules_are_one_declaration_and_a_move_to_the_next_version_touches_no_unit_row() -> Result<(), Failure> {
    run(ssot(&g03()))
}


// ---- connected (bar 4) ----

async fn connected(case: &Case) -> Result<(), Failure> {
    let fix = fixture(1).await?;
    let names = &fix.names;
    let unit = started(&fix, case).await?;
    let units = unit_rows(&fix, 0).await?;
    let held = units.iter().find(|row| row.unit() == unit).map(|row| (row.under().name().to_owned(), row.under().version())).ok_or_else(|| Failure::missing("row of the unit", &unit))?;
    if held != (case.kind.to_owned(), 1) {
        return Err(Failure::unequal("the kind the unit holds", &(case.kind, 1), &held));
    }
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&fix.lane.walls, fix.writer(0)?, store::action::fact::Column::Table).await?;
    let [_act, _project, _name, _version, class_attribute, _body] = support::project::carried_attributes()?;
    let mut classes = Vec::new();
    for fact in facts.iter().filter(|fact| fact.fact().attribute() == class_attribute) {
        classes.push(i64::from_be_bytes(<[u8; 8]>::try_from(fact.fact().value().encode().as_slice())?));
    }
    support::say!("connected: item {}: the unit row holds {held:?}; the wall's acts carry kind classes {classes:?}, the class of the unit's kind is {}", case.item, case.class.number());
    if !classes.contains(&case.class.number()) {
        return Err(Failure::missing("class of the unit's kind among those the wall's acts carry", &(case.class.number(), classes)));
    }
    denied(fix.send(0, fix.change(0, (case.next_good)(names, attribute::issue())?)?).await?, &Cause::of_record(RecordRefusal::UnitUnknown), "a change of a unit that was never started")?;
    let stranger = Starting::of_version(&unheld_version("no such kind", 1, &ticket(names, false)?)?)?;
    denied(fix.send(0, fix.start(0, &stranger)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a start of a kind the wall does not hold")?;
    let above = Starting::of_version(&kind_of(names, case.kind, 2)?)?;
    denied(fix.send(0, fix.start(0, &above)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a start of a version the wall never took")?;
    let rows_now = unit_rows(&fix, 0).await?.len();
    if rows_now == units.len() { Ok(()) } else { Err(Failure::unequal("the unit rows after a refused start", &units.len(), &rows_now)) }
}

#[test]
fn connected_g03_a_unit_whose_rules_are_judged_holds_the_kind_that_declares_them() -> Result<(), Failure> {
    run(connected(&g03()))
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
        other => return Err(Failure::unequal("an act proven by another wall's origin", "Unproven or an error", &other)),
    }
    // A start of a version above the one in force is refused: only what the wall carried is judged.
    let above = Starting::of_version(&kind_of(names, case.kind, 2)?)?;
    denied(fix.send(0, fix.start(0, &above)?).await?, &Cause::Kind(Rule::UnitOfNoKindInForce), "a version the wall never took")?;
    let units_after = unit_rows(&fix, 0).await?.len();
    support::say!("enforced: item {}: three entries refused, unit rows {units_before} before and {units_after} after", case.item);
    if units_before == units_after { Ok(()) } else { Err(Failure::unequal("the unit rows after a refused act", &units_before, &units_after)) }
}

#[test]
fn enforced_g03_a_start_breaking_a_rule_is_refused_at_the_one_door_and_writes_no_unit() -> Result<(), Failure> {
    run(enforced(&g03()))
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
    let (units_after, facts_after) = (unit_rows(&fix, 0).await?.len(), fact_rows(&fix, 0).await?.len());
    if units_after != units || facts_after != facts {
        return Err(Failure::unequal("the unit and fact rows after a refused act, none of its good start", &(units, facts), &(units_after, facts_after)));
    }
    ok(fix.send(0, fix.start(0, &good)?).await?, "the good start alone, whose id the refused act held")?;
    let (first, second) = (started(&fix, case).await?, started(&fix, case).await?);
    let facts_two = fact_rows(&fix, 0).await?.len();
    let changes = fix.world(0)?.command("two changes", Vec::new())?.changing((case.next_good)(names, first)?).changing((case.next_bad)(names, second)?);
    denied(fix.send(0, changes).await?, &case.next_cause,"a good change and a bad one in one act")?;
    let facts_now = fact_rows(&fix, 0).await?.len();
    if facts_now != facts_two {
        return Err(Failure::unequal("the fact rows after a refused act, none of its good change", &facts_two, &facts_now));
    }
    ok(fix.send(0, fix.change(0, (case.next_good)(names, first)?)?).await?, "the good change alone, its unit unmoved by the refused act")
}

#[test]
fn atomic_g03_a_broken_rule_beside_a_good_start_leaves_neither() -> Result<(), Failure> {
    run(atomic(&g03()))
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
fn isolated_g03_the_rules_judged_in_one_wall_leave_another_walls_record_unchanged() -> Result<(), Failure> {
    run(isolated(&g03()))
}


// ---- concurrent (bar 9) ----

/// `command` sent at wall 0 and kept with its outcome, in the order the wall's writer took it, for the replay.
async fn sent_kept(fix: &Fix, command: Command, kept: &mut Vec<(Command, Outcome)>) -> Result<Outcome, Failure> {
    let outcome = fix.send(0, command.clone()).await??;
    kept.push((command, outcome.clone()));
    Ok(outcome)
}

/// The facts `unit` holds, read back from its fact rows: the rows of each act of `acts` in order, each assertion setting its
/// attribute's value and each retraction taking it away.
fn held_by(rows: &[record::fact::FactRow<Read>], acts: &[Uuid]) -> std::collections::BTreeMap<Uuid, FactValue> {
    let mut held = std::collections::BTreeMap::new();
    for act in acts {
        let mut own: Vec<record::fact::FactRow<Read>> = rows.iter().filter(|row| row.tx() == *act).cloned().collect();
        record::fact::FactRow::in_sealed_order(&mut own);
        for row in own {
            if matches!(row.stance(), Stance::Assert) {
                let _was = held.insert(row.attribute(), row.value().clone());
            } else {
                let _was = held.remove(&row.attribute());
            }
        }
    }
    held
}

/// Audited: each refused racer is recorded refused with the rule's cause, by the caller's agent, with its reason.
async fn refusals_recorded(fix: &Fix, refusals: &[Uuid], expected: &Cause) -> Result<(), Failure> {
    let (world, writer) = (fix.world(0)?, fix.writer(0)?);
    let headers: Vec<transaction::Header<Cause, Read>> = rows(&fix.lane.walls, writer, store::transaction::Column::Table).await?;
    let held = triggers(&fix.lane.walls, writer).await?;
    for id in refusals {
        let header = headers.iter().find(|header| header.id() == *id).ok_or_else(|| Failure::missing("transaction row of this refused racer", id))?;
        let trigger = trigger_of(&fix.lane.walls, writer, *id).await?;
        let by = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger row of this refused racer", id))?;
        if header.outcome() != Recorded::Refused(expected.clone()) || by.agent() != world.agent || header.reason().is_empty() {
            return Err(Failure::unequal("the outcome, the agent and the reason recorded of a refused racer", &(Recorded::Refused(expected.clone()), world.agent, "a reason"), &(header.outcome(), by.agent(), header.reason())).within(id));
        }
    }
    Ok(())
}

/// Deterministic: wall 0's acts, the races in the order the writer took them, replay on a second database to the same outcomes and
/// rows. The control: the same acts with each race's two changes in the other order leave other rows, so the replay sees order.
async fn races_replayed(fix: &Fix, kept: &[(Command, Outcome)], races: &[usize]) -> Result<(), Failure> {
    let (world, writer) = (fix.world(0)?, fix.writer(0)?);
    let first = image_of(fix, 0).await?;
    let mut outcomes = vec![world.founded()?];
    outcomes.extend(fix.setup_outcomes.first().ok_or_else(|| Failure::missing("outcomes of the first wall", &fix.setup_outcomes))?.iter().cloned());
    outcomes.extend(kept.iter().map(|(_command, outcome)| outcome.clone()));
    let by = common::recorded(&fix.lane.walls, writer).await?;
    let second = fix.lane.sharing().await.map_err(|failure| failure.within("a second database"))?;
    let again = second.refound(world, &by, Clock::Replay(outcomes.clone())).await.map_err(|failure| failure.within("the refounding"))?;
    let mut replayed = vec![world.founded()?];
    for command in fix.setup.first().ok_or_else(|| Failure::missing("commands of the first wall", &fix.setup))?.iter().chain(kept.iter().map(|(command, _outcome)| command)) {
        replayed.push(again.apply(command.clone()).await.map_err(|refusal| Failure::from(refusal).within("the replay of an act"))?);
    }
    if outcomes != replayed {
        return Err(Failure::unequal("the outcomes of the replay of the races", &outcomes, &replayed));
    }
    let replay_image = common::image(&second.walls, &again).await?;
    if replay_image != first {
        return Err(Failure::unequal("the rows of the replay of the races", &first, &replay_image));
    }
    let mut swapped: Vec<Command> = kept.iter().map(|(command, _outcome)| command.clone()).collect();
    for place in races {
        let next = place.checked_add(1).ok_or_else(|| Failure::overflow("the place after a race's first change"))?;
        if next >= swapped.len() {
            return Err(Failure::unequal("the place of a race's second change, under the count of acts", &swapped.len(), &next));
        }
        swapped.swap(*place, next);
    }
    let third = fix.lane.sharing().await.map_err(|failure| failure.within("a third database"))?;
    let reversed = third.refound(world, &by, Clock::Replay(outcomes.clone())).await.map_err(|failure| failure.within("the refounding"))?;
    for command in fix.setup.first().ok_or_else(|| Failure::missing("commands of the first wall", &fix.setup))?.iter().chain(&swapped) {
        let _outcome = reversed.apply(command.clone()).await.map_err(|refusal| Failure::from(refusal).within("the reversed replay of an act"))?;
    }
    if common::image(&third.walls, &reversed).await? == first {
        return Err(Failure::unequal("the rows the races leave reversed", "other rows than in their order", &first));
    }
    Ok(())
}

/// Twenty rounds, two callers behind a barrier on one unit of one wall, each change holding the kind's rules against the unit as it
/// was started and breaking one rule against the state the other leaves. The wall's one writer takes them one at a time and judges
/// each against the state the act before it left (design.md section 8; 4.3), so in every round exactly one applies and the other is
/// refused with the rule's exact code; the refused act writes no fact row, and the unit's facts read back from the store are the
/// winner's. Each order is also sent one after the other, so both are proven whatever the race gave. The wall's acts, the races in
/// the order the writer took them, replay on a second database to the same outcomes and rows, and with each race reversed leave other
/// rows; each refused racer is recorded with its code, the caller's agent and its reason; the second wall's record is unchanged. A
/// good change and a bad one of one unit are no race under one rule (the bad change after the good one states what the unit holds),
/// so that pair is sent in each order.
async fn concurrent(case: &Case) -> Result<(), Failure> {
    let fix = fixture(2).await?;
    let (names, pair, expected) = (&fix.names, &case.racers, case.racers_cause.clone());
    let stranger = image_of(&fix, 1).await?;
    let mut kept: Vec<(Command, Outcome)> = Vec::new();
    let mut races: Vec<usize> = Vec::new();
    let mut refusals: Vec<Uuid> = Vec::new();
    let (mut left_won, mut right_won) = (0_usize, 0_usize);
    for round in 1..=20_usize {
        let start = (pair.start)(names)?;
        let unit = start.unit();
        let begun = applied(Ok(sent_kept(&fix, fix.start(0, &start)?, &mut kept).await?), &format!("round {round}: the start"))?.transaction();
        let (left, right) = (fix.change(0, (pair.left)(names, unit)?)?, fix.change(0, (pair.right)(names, unit)?)?);
        let barrier = Arc::new(Barrier::new(2));
        let mut tasks = Vec::new();
        for command in [left.clone(), right.clone()] {
            let (writer, barrier) = (fix.writer(0)?.clone(), Arc::clone(&barrier));
            tasks.push(tokio::spawn(async move {
                let _wait = barrier.wait().await;
                writer.apply(command).await
            }));
        }
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await??);
        }
        let [left_got, right_got] = <[Outcome; 2]>::try_from(results).map_err(|left| Failure::unequal("the outcomes of the two changes", "two", &left))?;
        // The loser was judged against the state the winner left, so the writer took the winner first.
        let (winner, loser, left_first) = match (&left_got, &right_got) {
            (Outcome::Applied(won), Outcome::Refused(lost)) if lost.cause() == expected => (won.transaction(), lost.transaction(), true),
            (Outcome::Refused(lost), Outcome::Applied(won)) if lost.cause() == expected => (won.transaction(), lost.transaction(), false),
            other => return Err(Failure::unrefused(&expected, &other).within(&("round", round, "one change applied and the other refused"))),
        };
        races.push(kept.len());
        if left_first {
            left_won = left_won.checked_add(1).ok_or_else(|| Failure::overflow("a count of the run"))?;
            kept.extend([(left, left_got), (right, right_got)]);
        } else {
            right_won = right_won.checked_add(1).ok_or_else(|| Failure::overflow("a count of the run"))?;
            kept.extend([(right, right_got), (left, left_got)]);
        }
        refusals.push(loser);
        let rows: Vec<record::fact::FactRow<Read>> = fact_rows(&fix, 0).await?.into_iter().filter(|row| row.unit() == unit).collect();
        if let Some(stray) = rows.iter().find(|row| row.tx() != begun && row.tx() != winner) {
            return Err(Failure::standing("fact row of the unit by an act that is neither its start nor the winner", &[stray]).within(&round));
        }
        let now = held_by(&rows, &[begun, winner]);
        let mut want = std::collections::BTreeMap::new();
        if left_first {
            let _was = want.insert(names.state, FactValue::text("cancelled")?);
            let _was = want.insert(names.at, FactValue::number(5));
            let _was = want.insert(names.reason, FactValue::text("late")?);
        } else {
            let _was = want.insert(names.state, FactValue::text("open")?);
        }
        if now != want {
            return Err(Failure::unequal("the facts the unit holds, the winner's", &want, &now).within(&round));
        }
    }
    // Each order of the race, made certain: one change, then the other on the same unit.
    for (first, second, what) in [(pair.left, pair.right, "cancelled, then the time and reason taken back"), (pair.right, pair.left, "the time and reason taken back, then cancelled")] {
        let start = (pair.start)(names)?;
        let won = sent_kept(&fix, fix.start(0, &start)?, &mut kept).await?;
        let one = sent_kept(&fix, fix.change(0, first(names, start.unit())?)?, &mut kept).await?;
        let two = sent_kept(&fix, fix.change(0, second(names, start.unit())?)?, &mut kept).await?;
        match (&won, &one, &two) {
            (Outcome::Applied(_), Outcome::Applied(_), Outcome::Refused(lost)) if lost.cause() == expected => refusals.push(lost.transaction()),
            other => return Err(Failure::unrefused(&expected, &other).within(&(what, "the start and the first change applied and the second refused"))),
        }
    }
    // The good change and the bad one of one unit, each order one after the other: the bad first is refused by the rule; the bad
    // after the good states what the unit holds and is refused as a change of nothing (`ChangesNothing`, JG512).
    for (bad_first, want) in [(true, case.next_cause.clone()), (false, Cause::of_transaction(transaction::refusal::Refusal::ChangesNothing))] {
        let start = (case.good)(names)?;
        let _started = sent_kept(&fix, fix.start(0, &start)?, &mut kept).await?;
        let (good, bad) = (fix.change(0, (case.next_good)(names, start.unit())?)?, fix.change(0, (case.next_bad)(names, start.unit())?)?);
        let order = if bad_first { [bad, good] } else { [good, bad] };
        let mut got = Vec::new();
        for command in order {
            got.push(sent_kept(&fix, command, &mut kept).await?);
        }
        let bad_got = if bad_first { got.first() } else { got.last() };
        let good_got = if bad_first { got.last() } else { got.first() };
        match (good_got, bad_got) {
            (Some(Outcome::Applied(_)), Some(Outcome::Refused(lost))) if lost.cause() == want => {}
            other => return Err(Failure::unrefused(&want, &other).within(&("the good change applied and the bad one refused, the bad first", bad_first))),
        }
    }
    refusals_recorded(&fix, &refusals, &expected).await?;
    // Isolated: the races on wall 0 left wall 1's record as it was.
    let stranger_now = image_of(&fix, 1).await?;
    if stranger_now != stranger {
        return Err(Failure::unequal("wall 1's record after the races on wall 0", &stranger, &stranger_now));
    }
    races_replayed(&fix, &kept, &races).await?;
    support::say!("concurrent: item {}: 20 rounds of two changes racing under one rule ({left_won} won by the cancel, {right_won} by the taking back), exactly one applied and one refused {} each round, the winner's facts read back, both orders sent one after the other, the races replayed", case.item, expected.code());
    Ok(())
}

#[test]
fn concurrent_g03_a_price_and_an_asking_race_under_one_rule_in_twenty_rounds_and_exactly_one_applies() -> Result<(), Failure> {
    run(concurrent(&g03()))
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
        let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| Failure::missing("transaction row", &(what, id)))?;
        let trigger = trigger_of(&fix.lane.walls, writer, id).await?;
        let own_trigger = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger row", &(what, trigger)))?;
        support::say!("audited: item {}: {what}: outcome {:?}, reason {:?}, agent {}", case.item, header.outcome(), header.reason(), own_trigger.agent());
        if header.outcome() != outcome {
            return Err(Failure::unequal("the outcome recorded", &outcome, &header.outcome()).within(what));
        }
        if own_trigger.agent() != world.agent || header.reason().is_empty() {
            return Err(Failure::unequal("the agent and the reason recorded", &(world.agent, "a reason"), &(own_trigger.agent(), header.reason())).within(what));
        }
    }
    Ok(())
}

#[test]
fn audited_g03_a_refused_rule_is_recorded_with_its_operator_code_its_agent_and_its_reason() -> Result<(), Failure> {
    run(audited(&g03()))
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
    if plain { Err(Failure::standing("sensitive fact stored as plain text", &[case.plain])) } else { Ok(()) }
}

#[test]
fn private_g03_a_unit_whose_rules_are_judged_stores_its_sensitive_fact_as_ciphertext() -> Result<(), Failure> {
    run(private(&g03()))
}


// ---- load (bar 14) ----

/// What runs on this machine: 10,000 good starts in acts of 166 by 8 callers, then 500 refused starts one act each, each timed.
/// The box job (10 companies, 200,000 units, `--cpus=2 --memory=1g`) is not run.
async fn load(case: &Case) -> Result<(), Failure> {
    const PER_ACT: usize = 100;
    const CALLERS: usize = 8;
    const UNITS: usize = 10_000;
    const REFUSED: usize = 500;
    let fix = Arc::new(fixture_on(lane_of(8).await?, 1).await?);
    let acts = UNITS.div_ceil(PER_ACT);
    let made = Instant::now();
    let mut callers = Vec::new();
    for caller in 0..CALLERS {
        let fix = Arc::clone(&fix);
        let good = case.good;
        callers.push(tokio::spawn(async move {
            let mut each = caller;
            while each < acts {
                let here = PER_ACT.min(each.checked_mul(PER_ACT).and_then(|before| UNITS.checked_sub(before)).ok_or_else(|| Failure::overflow("the units left for this act"))?);
                let mut command = fix.world(0)?.command("starts units", Vec::new())?;
                for _unit in 0..here {
                    command = command.starting(good(&fix.names)?);
                }
                ok(fix.send(0, command).await?, "an act of starts")?;
                each = each.checked_add(CALLERS).ok_or_else(|| Failure::overflow("a count of the run"))?;
            }
            Ok::<(), Failure>(())
        }));
    }
    for caller in callers {
        caller.await??;
    }
    let started_ms = made.elapsed().as_millis().max(1);
    support::say!("load: item {}: {UNITS} good starts in {acts} acts by {CALLERS} callers: {started_ms} ms, {} units a second", case.item, u128::try_from(UNITS)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(started_ms)).ok_or_else(|| Failure::overflow("the units a second"))?);
    let mut slowest = 0_u128;
    let began = Instant::now();
    for _each in 0..REFUSED {
        let one = Instant::now();
        denied(fix.send(0, fix.start(0, &(case.bad)(&fix.names)?)?).await?, &case.bad_cause,"a refused start")?;
        slowest = slowest.max(one.elapsed().as_millis());
    }
    let total = began.elapsed().as_millis().max(1);
    support::say!("load: item {}: {REFUSED} refused starts one act each: {total} ms, {} a second, the slowest {slowest} ms", case.item, u128::try_from(REFUSED)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(total)).ok_or_else(|| Failure::overflow("the units a second"))?);
    common::writes_floor(REFUSED, total)?;
    Ok(())
}

#[test]
fn load_g03_ten_thousand_starts_judged_by_rules_and_five_hundred_refused_starts_run_locally() -> Result<(), Failure> {
    run(load(&g03()))
}

// ---- G03 through the writer, beyond the case ----

#[test]
fn correct_g03_a_time_without_its_reason_and_a_cancelled_state_without_its_time_are_refused_with_their_own_codes() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        denied(fix.send(0, fix.start(0, &ticket_start(names, "open", vec![number(names.at, 5)])?)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustBeEqual)), "a time with no reason")?;
        ok(fix.send(0, fix.start(0, &ticket_start(names, "open", vec![number(names.at, 5), text(names.reason, "late")?])?)?).await?, "a time and a reason together")?;
        let unit = ticket_start(names, "open", Vec::new())?;
        ok(fix.send(0, fix.start(0, &unit)?).await?, "an open ticket stating neither")?;
        denied(fix.send(0, fix.change(0, moving(unit.unit(), vec![text(names.state, "cancelled")?]))?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::MustImply)), "cancelled with no time")?;
        ok(fix.send(0, fix.change(0, moving(unit.unit(), vec![text(names.state, "cancelled")?, number(names.at, 9), text(names.reason, "gone")?]))?).await?, "cancelled with its time and its reason")
    })
}

// ---- G16 and G02 through the writer: the writer gives the rule the act and the holdings (a762f420); a start has no earlier act and
// no leg opens the holding, so the rule refuses and never passes ----

fn start_of(names: &Names, kind: &str, more: Vec<FactAsk>) -> Result<Starting, Failure> {
    let mut start = Starting::of_version(&kind_of(names, kind, 1)?)?.stating(text(names.state, "open")?);
    for fact in more {
        start = start.stating(fact);
    }
    Ok(start)
}

#[test]
fn correct_g16_a_rule_over_the_agents_of_two_acts_is_refused_no_earlier_act_jg1334() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let start = start_of(&fix.names, "approval", vec![text(fix.names.request, "buy")?])?;
        denied(fix.send(0, fix.start(0, &start)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::NoEarlierAct)), "an act under a kind whose rule reads the agent of an earlier act, and a start has none")?;
        support::say!("correct: g16: the writer gives the rule the act, and no earlier act exists, so the rule answers {}, never a pass", OperatorRefusal::NoEarlierAct.code());
        Ok(())
    })
}

#[test]
fn correct_g02_a_rule_over_a_holding_is_refused_holding_missing_jg1336() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let start = start_of(&fix.names, "credit", vec![FactAsk::new(fix.names.limit, FactValue::amount(100)?, Stance::Assert)])?;
        denied(fix.send(0, fix.start(0, &start)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::HoldingMissing)), "an act under a kind whose rule reads a holding no memory and no leg opens")?;
        support::say!("correct: g02: the writer gives the rule the holdings, and none holds this one, so the rule answers {}, never a pass", OperatorRefusal::HoldingMissing.code());
        Ok(())
    })
}

#[test]
fn enforced_g16_and_g02_a_refused_act_writes_no_unit_and_is_recorded_with_its_cause() -> Result<(), Failure> {
    run(async {
        let fix = fixture(1).await?;
        let names = &fix.names;
        let before = unit_rows(&fix, 0).await?.len();
        let approving = start_of(names, "approval", vec![text(names.request, "buy")?])?;
        let first = refused(fix.send(0, fix.start(0, &approving)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::NoEarlierAct)), "the approval start")?;
        let lending = start_of(names, "credit", vec![FactAsk::new(names.limit, FactValue::amount(100)?, Stance::Assert)])?;
        let second = refused(fix.send(0, fix.start(0, &lending)?).await?, &kind_cause(KindRefusal::Operator(OperatorRefusal::HoldingMissing)), "the credit start")?;
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&fix.lane.walls, fix.writer(0)?, store::transaction::Column::Table).await?;
        for (id, cause) in [(first.transaction(), OperatorRefusal::NoEarlierAct), (second.transaction(), OperatorRefusal::HoldingMissing)] {
            let header = headers.iter().find(|header| header.id() == id).ok_or_else(|| Failure::missing("transaction row", &id))?;
            support::say!("enforced: {}: recorded outcome {:?}, reason {:?}", cause.code(), header.outcome(), header.reason());
        }
        let after = unit_rows(&fix, 0).await?.len();
        if before == after { Ok(()) } else { Err(Failure::unequal("the unit rows after two refused acts", &before, &after)) }
    })
}

// ---- G18 at the door the writer calls for a node: Membership::judged ----

fn series_kind(number: Uuid) -> Result<unit::membership::Membership, Failure> {
    use operators::rule::{Filter, Fold};
    let issued = Filter::all().of_kind("invoice")?.in_state("issued")?;
    let fold = |function: Fold| Operand::Fold { function, attribute: number, fact_type: FactType::Number, filter: issued.clone() };
    let at_least_one = Guard::declared(fold(Fold::Minimum), Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(1))))?;
    let top = Guard::declared(fold(Fold::Maximum), Operator::Equal, Operand::Count(issued.clone()))?;
    let different = Guard::declared(fold(Fold::Distinct), Operator::Equal, Operand::Count(issued.clone()))?;
    let not_empty = Guard::declared(Operand::Count(issued.clone()), Operator::GreaterThan, Operand::Constant(Value::fact(FactValue::number(0))))?;
    let mut stating = unit::membership::Membership::stating(attribute::issue(), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["issued", "draft"], unit::membership::Direction::Flat)
        .and_then(|stating| stating.rule("open", "issued", unit::membership::Count::any(), unit::membership::Count::any()))
        .and_then(|stating| stating.rule("open", "draft", unit::membership::Count::any(), unit::membership::Count::any()))?;
    for rule in [at_least_one, top, different] {
        let guarded = Guard::declared(Operand::Check(Box::new(not_empty.clone())), Operator::Implies, Operand::Check(Box::new(rule)))?;
        stating = stating.ruled(guarded)?;
    }
    Ok(stating.declared()?)
}

fn judged_numbers(kind: &unit::membership::Membership, number: Uuid, held: &[(i64, &str)]) -> Result<(), KindRefusal> {
    let facts: Vec<[base::fact::Fact; 1]> = held.iter().map(|(value, _state)| [base::fact::Fact::of(number, FactValue::number(*value))]).collect();
    let members: Vec<operators::rule::NodeMember<'_>> = held.iter().zip(facts.iter()).map(|((_value, state), each)| operators::rule::NodeMember::of(base::id::issue(), "invoice", state, each)).collect();
    kind.judged(base::id::issue(), &[], &members, 1_000)
}

#[test]
fn correct_g18_a_membership_kind_refuses_a_series_with_a_gap_a_repeat_or_a_start_past_one_and_holds_one_to_n() -> Result<(), Failure> {
    let number = attribute::issue();
    let kind = series_kind(number)?;
    let want = |what: &str, got: Result<(), KindRefusal>, want: Result<(), KindRefusal>| if got == want { Ok(()) } else { Err(Failure::unequal("the judgement of the series", &want, &got).within(what)) };
    want("1 to 3", judged_numbers(&kind, number, &[(1, "issued"), (2, "issued"), (3, "issued")]), Ok(()))?;
    want("an empty series", judged_numbers(&kind, number, &[]), Ok(()))?;
    want("drafts are outside the series", judged_numbers(&kind, number, &[(1, "issued"), (9, "draft")]), Ok(()))?;
    let implied = Err(KindRefusal::Operator(OperatorRefusal::MustImply));
    want("a gap", judged_numbers(&kind, number, &[(1, "issued"), (3, "issued")]), implied.clone())?;
    want("a repeat", judged_numbers(&kind, number, &[(1, "issued"), (2, "issued"), (2, "issued")]), implied.clone())?;
    want("starting at 2", judged_numbers(&kind, number, &[(2, "issued"), (3, "issued")]), implied.clone())?;
    support::say!("correct: g18: a series of 1 to 3 holds; a gap, a repeat and a start at 2 are refused {}", OperatorRefusal::MustImply.code());
    Ok(())
}

#[test]
fn ssot_g18_a_membership_kind_writes_its_series_rules_and_reads_them_back_the_same() -> Result<(), Failure> {
    use unit::shelf::Body;
    let number = attribute::issue();
    let kind = series_kind(number)?;
    let mut written = Vec::new();
    kind.put(&mut written);
    let back = <unit::membership::Membership as Body>::get(&mut written.as_slice())?;
    if back.node_rules() != kind.node_rules() {
        return Err(Failure::unequal("the rules read back", kind.node_rules(), back.node_rules()));
    }
    support::say!("ssot: g18: {} rules written in {} bytes and read back equal", back.node_rules().each().count(), written.len());
    Ok(())
}

// ---- compile proof (bar 11) ----

#[test]
fn compile_proof_g03_each_program_of_the_conditional_rule_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs("g03", &[
        "own/implies-on-a-number.rs",
        "own/implies-on-a-yes-or-no-compiles.rs",
        "own/logical-implemented-outside-the-crate.rs",
        "own/rule-built-without-its-declaration.rs",
        "own/operand-matched-without-the-new-operands.rs",
        "operators/operator-set-is-closed.rs",
        "operators/operator-rule-declared-compiles.rs",
    ])
}

#[test]
fn compile_proof_g02_g16_g18_each_program_of_the_context_and_the_fold_compiles_or_is_refused_as_it_expects() -> Result<(), Failure> {
    proof::run_programs("g02-g16-g18", &[
        "own/acts-matched-without-unknown.rs",
        "own/acts-matched-whole-compiles.rs",
        "operators/fold-matched-without-distinct.rs",
        "own/context-built-with-its-fields.rs",
        "operators/operator-types-are-send-and-sync-compiles.rs",
    ])
}

#[test]
fn ssot_g03_g16_g02_a_kind_writes_its_rules_and_reads_them_back_the_same() -> Result<(), Failure> {
    use unit::shelf::Body;
    let names = Names::new();
    for (what, kind) in [("ticket", ticket(&names, false)?), ("approval", approval(&names)?), ("credit", credit(&names)?)] {
        let mut written = Vec::new();
        kind.put(&mut written);
        let back = <Entity as Body>::get(&mut written.as_slice())?;
        if back != kind {
            return Err(Failure::unequal("the kind read back", &kind, &back).within(what));
        }
        support::say!("ssot: {what}: written in {} bytes and read back equal", written.len());
    }
    Ok(())
}

#[test]
fn enforced_g03_g16_g02_a_kind_cannot_declare_a_rule_over_a_fact_it_does_not_describe() -> Result<(), Failure> {
    let names = Names::new();
    let stranger = attribute::issue();
    let over = |operand: Operand, other: Operand, operator: Operator| -> Result<Result<Entity, KindRefusal>, Failure> {
        let rule = Guard::declared(operand, operator, other)?;
        Ok(Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.ruled(rule)))
    };
    let flag = Operand::Constant(Value::fact(FactValue::yes_no(true)));
    let unknown = |what: &str, got: Result<Result<Entity, KindRefusal>, Failure>| -> Result<(), Failure> {
        match got? {
            Err(KindRefusal::AttributeNotInKind) => Ok(()),
            other => Err(Failure::unrefused(&KindRefusal::AttributeNotInKind, &other).within(what)),
        }
    };
    unknown("a presence of an undescribed fact", over(present(stranger), flag.clone(), Operator::Equal))?;
    unknown("a stated undescribed fact", over(Operand::Stated(stranger), flag.clone(), Operator::Equal))?;
    unknown("the agent of the act that asserted an undescribed fact", over(Operand::AgentOfEarlier { holder: Holder::Unit, attribute: stranger }, Operand::ActAgent, Operator::NotEqual))?;
    let inner = Guard::declared(present(stranger), Operator::Equal, flag.clone())?;
    unknown("a condition over an undescribed fact", over(Operand::Check(Box::new(inner)), flag, Operator::Implies))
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
