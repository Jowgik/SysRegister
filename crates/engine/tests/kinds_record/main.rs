//! The record of kinds (founder-rulings.md, 2026-11-18, "1. yes 2. whole version 3. yes"): a project holds a developer's kinds
//! once, as acts that declare each version; each wall takes a version by its own move act, sealed in its own record and holding the
//! whole version; the move is the moment the version comes in for the wall. A wall may skip versions and the move is checked against
//! the version it moves to. Each check is named by its bar. Bar 13 (mutants) is not run, by his word. No assert macro (clippy.toml):
//! each check returns `Result<(), Failure>` (`support::failure`).

mod common;

use unit::records::Stateful;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use fixture::ProjectWall;
use common::{Lane, World, applied, denied, lane, lane_of, ok, rows, run, trigger_of, triggers};
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::row::Declaration;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use record::fact::{Stance};
use record::start::Start;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use sqlx::postgres::PgPoolOptions;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use store::action::fact::Column as ActionFactColumn;
use store::stored::Cell;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};
use engine::kind_rules::kinds::HeldKind;
pub(crate) use fixture::carry::carry;

/// The kind every check uses, its name.
const KIND: &str = "task";

fn entity(state: Uuid, first: &str, steps: &[(&str, &str)]) -> Result<Entity, Failure> {
    let mut body = Entity::new(state, first, Sensitivity::NotSensitive, unit::access::Access::Open)?;
    for (from, to) in steps {
        body = body.then(from, to)?;
    }
    Ok(body)
}

/// The versions of the kind "task" the project declares: each names every state the one before it names, so a move to the next
/// breaks no unit; `narrow` is another version 2 that names none of the states of version 1, and `breaking` the version after the
/// chain's last that names none of the states of version 1 either.
struct Versions {
    chain: Vec<Version<Entity>>,
    narrow: Version<Entity>,
    /// The version after the last of the chain, in the chain's own project: it names none of the states the chain names.
    breaking: Version<Entity>,
    /// The version after the last of the chain, which drops the last state the chain added: a removal.
    removing: Version<Entity>,
}

fn versions(project: Uuid, state: Uuid, count: usize) -> Result<Versions, Failure> {
    let mut shelf = Shelf::<Entity>::of(project);
    let mut chain = Vec::new();
    let mut narrow = None;
    for number in 1..=count {
        let mut steps = vec![("open", "closed")];
        let extra: Vec<(String, String)> = (1..number).map(|each| (String::from("closed"), format!("s{each}"))).collect();
        steps.extend(extra.iter().map(|(from, to)| (from.as_str(), to.as_str())));
        let (next, version) = shelf.declared(KIND, entity(state, "open", &steps)?)?;
        shelf = next;
        chain.push(version);
        if number == 1 {
            narrow = Some(shelf.declared(KIND, entity(state, "new", &[("new", "old")])?)?.1);
        }
    }
    let (_shelf, breaking) = shelf.declared(KIND, entity(state, "new", &[("new", "old")])?)?;
    let (_shelf, removing) = shelf.declared(KIND, entity(state, "open", &[("open", "closed"), ("closed", "s1")])?)?;
    Ok(Versions { chain, narrow: narrow.ok_or_else(|| Failure::missing("narrow version of a chain of this many versions", &count))?, breaking, removing })
}

impl Versions {
    fn at(&self, number: usize) -> Result<&Version<Entity>, Failure> {
        number.checked_sub(1).and_then(|place| self.chain.get(place)).ok_or_else(|| Failure::missing("version of this number, from 1, in a chain of this many", &(number, self.chain.len())))
    }
}

/// A version the project declares, carried only with the proof that the wall's declarations stand for every attribute it names.
fn declared_by(world: &World, project: Uuid, version: &Version<Entity>) -> Result<Carried, Failure> {
    Ok(Carried::declared(project, version, &world.standing_declarations()?)?)
}

/// A version a wall moves to, carried only with the proof that the wall's declarations stand for every attribute it names and with the
/// project's declaring act of it as the project's wall sealed it.
fn moved_by(world: &World, project: Uuid, version: &Version<Entity>, sealed: Declaring) -> Result<Carried, Failure> {
    Ok(Carried::moved(project, version, sealed, &world.standing_declarations()?)?)
}

/// A project: a wall that holds acts which declare versions and nothing else. Its founding declares `state`, the attribute its
/// versions name, so the declaration door (JG056) admits each version it carries.
async fn project(lane: &Lane, state: Uuid) -> Result<(World, Writer, ProjectWall), Failure> {
    let mut world = World::generic();
    world.attribute = state;
    lane.found_project(world, Clock::System).await
}

/// A wall of units under the project `project`: the world's attribute is the state of its kind, declared once, and the wall's founding
/// act moves to the project's agent kind, so the wall belongs to the one project its versions come from.
async fn business(lane: &Lane, state: Uuid, project: &ProjectWall) -> Result<(World, Writer), Failure> {
    let mut world = World::generic();
    world.attribute = state;
    let writer = lane.found_under(project, &mut world, Clock::System).await?;
    ok(writer.apply(world.bootstrap()?).await, "the wall declares the state attribute")?;
    Ok((world, writer))
}

/// The project declares `version`; the act as the project's wall sealed it (`support::declared_by`).
async fn declares(walls: &Walls, world: &World, writer: &Writer, version: &Version<Entity>) -> Result<Declaring, Failure> {
    let act = applied(writer.apply(carry(world, &declared_by(world, writer.wall(), version)?)?).await, "the project declares the version")?.transaction();
    support::declared_by(walls, writer, act, &common::sealer_of(writer.wall())).await
}

/// The project wall `project` declared `version` by the act `sealed`; the wall moves to it.
async fn moves(world: &World, writer: &Writer, project: Uuid, version: &Version<Entity>, sealed: Declaring) -> Result<Result<Outcome, Refusal>, Failure> {
    Ok(writer.apply(carry(world, &moved_by(world, project, version, sealed)?)?).await)
}

/// A second project wall that holds the first version of the chain and then the narrow version, so the narrow version has a declaring act
/// of its own (the first project's second version is the chain's): the wall of the project and the narrow version's act.
async fn narrowed(lane: &Lane, state: Uuid, all: &Versions) -> Result<(Uuid, Declaring), Failure> {
    let (pworld, pwriter, _pwall) = project(lane, state).await?;
    let _first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
    Ok((pwriter.wall(), declares(&lane.walls, &pworld, &pwriter, &all.narrow).await?))
}

fn pinned(world: &World, state: &str, version: &Version<Entity>) -> Result<Starting, Failure> {
    Ok(Starting::of_version(version)?.stating(FactAsk::new(world.attribute, FactValue::text(state)?, Stance::Assert)))
}

fn step(world: &World, unit: Uuid, state: &str) -> Result<Command, Failure> {
    Ok(world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(FactAsk::new(world.attribute, FactValue::text(state)?, Stance::Assert))))
}

fn cause(rule: Rule) -> Cause {
    Cause::Kind(rule)
}

/// A version a sealed act carries, read back from the act's action facts: the act's stated kind of carrying, its project, the
/// version's declaration row (under the wall that read it and the nil transaction) and how many facts the act states.
struct Stored {
    act: FactValue,
    project: FactValue,
    row: Declaration<Read>,
    facts: usize,
}

impl Stored {
    /// The version's name, number, class and body: what a project's copy and a wall's copy of one version have in common.
    fn bytes(&self) -> (String, i64, i64, Vec<u8>) {
        (self.row.name().to_owned(), self.row.version(), self.row.held().class().number(), self.row.held().encoded())
    }
}

/// The versions the sealed acts of a wall carry, read from the action facts rows.
async fn acts_of(lane: &Lane, writer: &Writer) -> Result<Vec<Stored>, Failure> {
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&lane.walls, writer, ActionFactColumn::Table).await?;
    let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
    let six = support::project::carried_attributes()?;
    for fact in facts.iter().filter(|fact| six.contains(&fact.fact().attribute())) {
        let _before = by_action.entry(fact.action()).or_default().insert(fact.fact().attribute(), fact.fact().value().clone());
    }
    let mut found = Vec::new();
    for held in by_action.values() {
        let [act_attribute, project_attribute, ..] = six;
        let (act, project) = (held.get(&act_attribute), held.get(&project_attribute));
        let row = Carried::stored(writer.wall(), Uuid::nil(), held.iter().map(|(attribute, value)| (*attribute, value)))?.into_row();
        // The founding act of every wall carries the first agent's kind; the checks read the versions of the kind under test.
        if row.name() == KIND {
            let (Some(act), Some(project)) = (act, project) else { return Err(Failure::missing("act or project a carrying act states", held)) };
            found.push(Stored { act: act.clone(), project: project.clone(), row, facts: held.len() });
        }
    }
    Ok(found)
}

async fn fact_rows(lane: &Lane, writer: &Writer) -> Result<Vec<String>, Failure> {
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&lane.walls, writer, ActionFactColumn::Table).await?;
    let mut shown_rows: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
    shown_rows.sort();
    Ok(shown_rows)
}

// ---- immutable (bar 1) ----

#[test]
fn immutable_a_tampered_version_row_or_move_row_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 1)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "the move")?;
        for each in [&pwriter, &writer] {
            let clean = lane.walls.verify(each, &Publication::Nothing).await?;
            if !clean.findings().is_empty() {
                return Err(Failure::standing("finding of a clean wall", clean.findings()));
            }
        }
        let pool = PgPoolOptions::new().max_connections(2).connect(&lane.url).await?;
        let body = support::project::carried_attributes()?[5];
        for each in [&pwriter, &writer] {
            let forged = Cell::Bytes(b"forged".to_vec()).value();
            let mut update = Query::update();
            let statement = update
                .table(ActionFactColumn::Table)
                .value(ActionFactColumn::Value, Expr::val(forged))
                .and_where(Expr::col(ActionFactColumn::Wall).eq(Expr::val(Cell::Id(each.wall()).value())))
                .and_where(Expr::col(ActionFactColumn::Attribute).eq(Expr::val(Cell::Id(body).value())));
            let (sql, values) = statement.build(PostgresQueryBuilder);
            let mut query = sqlx::query(engine::store::Prepared::checked(sql));
            for value in values.0 {
                query = Param::of(value)?.bind(query);
            }
            let done = query.execute(&pool).await?;
            if done.rows_affected() == 0 {
                return Err(Failure::unequal("the rows the tampering touched", "1 or more", &done.rows_affected()));
            }
            let report = lane.walls.verify(each, &Publication::Nothing).await?;
            support::say!("immutable: tampered the body of a version in wall {}: findings {:?}", each.wall(), report.findings());
            if report.findings().is_empty() {
                return Err(Failure::missing("finding of the tampered version or move row", report.findings()));
            }
        }
        pool.close().await;
        Ok(())
    })
}

// ---- deterministic (bar 2) ----

#[test]
fn deterministic_a_wall_that_moved_v1_then_straight_to_v3_replays_to_the_same_rows() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 3)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let _second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        let third = declares(&lane.walls, &pworld, &pwriter, all.at(3)?).await?;
        let mut world = World::generic();
        world.attribute = state;
        let writer = lane.found_under(&pwall, &mut world, Clock::System).await?;
        let start = pinned(&world, "open", all.at(1)?)?;
        let unit = start.unit();
        let mut list: Vec<Command> = vec![world.bootstrap()?.into()];
        list.push(carry(&world, &moved_by(&world, pwriter.wall(), all.at(1)?, first)?)?);
        list.push(world.starts(&start)?);
        list.push(step(&world, unit, "closed")?);
        list.push(carry(&world, &moved_by(&world, pwriter.wall(), all.at(3)?, third)?)?);
        list.push(step(&world, unit, "s2")?);
        let mut outcomes = vec![world.founded()?];
        for command in &list {
            outcomes.push(writer.apply(command.clone()).await?);
        }
        let moved = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
        if moved != outcomes.len() {
            return Err(Failure::unequal("the acts of the scenario applied, all of them", &outcomes.len(), &moved).within(&outcomes));
        }
        let first = (common::image(&lane.walls, &writer).await?, fact_rows(&lane, &writer).await?);
        let by = common::recorded(&lane.walls, &writer).await?;
        let second_lane = lane.sharing().await?;
        let again = second_lane.refound(&world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed = vec![world.founded()?];
        for command in &list {
            replayed.push(again.apply(command.clone()).await?);
        }
        let second = (common::image(&second_lane.walls, &again).await?, fact_rows(&second_lane, &again).await?);
        if outcomes != replayed {
            return Err(Failure::unequal("the outcomes of the replay", &outcomes, &replayed));
        }
        if first == second { Ok(()) } else { Err(Failure::unequal("the rows of the replay", &first, &second)) }
    })
}

// ---- ssot (bar 3) ----

#[test]
fn ssot_a_version_is_declared_once_in_the_project_and_each_wall_holds_that_copy_only() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 2)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let _second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
        let declared = acts_of(&lane, &pwriter).await?;
        let taken = acts_of(&lane, &writer).await?;
        let outside = engine::schema::Step::each().filter(|step| step.number() == 51).count();
        if outside != 0 {
            return Err(Failure::unequal("the schema steps numbered 51, the kind declarations outside the seal", &0_usize, &outside));
        }
        // The facts a copy carries but its one first fact, or none when it carries none.
        let beyond_first = |copy: &Stored| copy.facts.checked_sub(1);
        let same = declared.first().zip(taken.first()).is_some_and(|(project_copy, wall_copy)| {
            declared.len() == 2 && taken.len() == 1 && project_copy.act != wall_copy.act && beyond_first(project_copy) == beyond_first(wall_copy)
        });
        let (declared_bytes, taken_bytes): (Vec<_>, Vec<_>) = (declared.iter().map(Stored::bytes).collect(), taken.iter().map(Stored::bytes).collect());
        if same && taken_bytes.iter().all(|copy| declared_bytes.contains(copy)) { Ok(()) } else { Err(Failure::unequal("the wall's one copy, one of the project's two declared versions, and whether their acts carry as many facts", &(&declared_bytes, true), &(&taken_bytes, same))) }
    })
}

// ---- connected (bar 4) ----

#[test]
fn connected_each_unit_traces_to_its_kind_version_its_project_and_its_generic_kind() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 1)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
        let start = pinned(&world, "open", all.at(1)?)?;
        ok(writer.apply(world.starts(&start)?).await, "a unit of the kind starts")?;
        let units: Vec<Start<Read>> = rows(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        let held = units.iter().find(|row| row.unit() == start.unit()).map(Start::under).ok_or_else(|| Failure::missing("kind of the unit's start row", &(start.unit(), &units)))?;
        let name = held.name().as_bytes().to_vec();
        let number = held.version();
        let moved = acts_of(&lane, &writer).await?;
        let taken = moved.iter().find(|each| each.row.name().as_bytes() == name.as_slice() && each.row.version() == number).ok_or_else(|| Failure::missing("move act of the wall that carries the unit's version", held))?;
        let declared = acts_of(&lane, &pwriter).await?;
        let project_wall = FactValue::bytes(pwriter.wall().as_bytes())?;
        let in_project = declared.iter().any(|each| taken.project == project_wall && each.bytes() == taken.bytes());
        let generic = taken.row.held().class().number();
        if in_project && generic == unit::shelf::Class::Entity.number() { Ok(()) } else { Err(Failure::unequal("whether the unit's version is one the project declared, and the number of its generic kind", &(true, unit::shelf::Class::Entity.number()), &(in_project, generic))) }
    })
}

// ---- correct (bar 5) ----

#[test]
fn correct_a_move_while_a_unit_breaks_the_new_version_is_refused_and_the_wall_stays_on_its_version() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 2)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        let breaking = declares(&lane.walls, &pworld, &pwriter, &all.breaking).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
        let start = pinned(&world, "open", all.at(1)?)?;
        ok(writer.apply(world.starts(&start)?).await, "a unit starts")?;
        ok(writer.apply(step(&world, start.unit(), "closed")?).await, "open to closed under v1")?;
        denied(moves(&world, &writer, pwriter.wall(), &all.breaking, breaking).await?, &cause(Rule::MoveBreaksUnit), "a version that names neither state")?;
        let after = pinned(&world, "open", all.at(2)?)?;
        denied(writer.apply(world.starts(&after)?).await, &cause(Rule::UnitOfNoKindInForce), "the wall never took version 2")?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(2)?, second).await?, "a version that breaks no unit")?;
        ok(writer.apply(world.starts(&after)?).await, "version 2 taken")
    })
}

#[test]
fn correct_a_wall_skips_versions_and_a_refused_move_names_every_unit_that_blocks_it() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 3)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let _first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let _second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        let third = declares(&lane.walls, &pworld, &pwriter, all.at(3)?).await?;
        let fourth = declares(&lane.walls, &pworld, &pwriter, &all.removing).await?;
        // Expand only: from nothing straight to v3.
        ok(moves(&world, &writer, pwriter.wall(), all.at(3)?, third).await?, "a wall takes v3 with v1 and v2 never taken")?;
        let mut in_s2 = Vec::new();
        for _each in 0_i32..3_i32 {
            let start = pinned(&world, "open", all.at(3)?)?;
            ok(writer.apply(world.starts(&start)?).await, "a unit starts under v3")?;
            ok(writer.apply(step(&world, start.unit(), "closed")?).await, "open to closed")?;
            ok(writer.apply(step(&world, start.unit(), "s2")?).await, "closed to s2, a state only v3 names")?;
            in_s2.push(start.unit());
        }
        let in_closed = pinned(&world, "open", all.at(3)?)?;
        ok(writer.apply(world.starts(&in_closed)?).await, "a unit starts in the kind's first state")?;
        ok(writer.apply(step(&world, in_closed.unit(), "closed")?).await, "open to closed")?;
        in_s2.sort();
        // A removal: v4 drops s2. The refusal is the code; the units are asked of the writer, all three and no other.
        let carried = moved_by(&world, pwriter.wall(), &all.removing, fourth)?;
        denied(writer.apply(carry(&world, &carried)?).await, &cause(Rule::MoveBreaksUnit), "v4 drops s2 while three units are in it")?;
        let named = writer.blocking(carried, base::id::issue(), 0).await?;
        if named == in_s2 { Ok(()) } else { Err(Failure::unequal("the units the writer names as the move's blockers", &in_s2, &named)) }
    })
}

#[test]
fn correct_a_move_straight_to_a_removing_version_is_checked_against_that_version() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 3)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let _second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        let _third = declares(&lane.walls, &pworld, &pwriter, all.at(3)?).await?;
        let fourth = declares(&lane.walls, &pworld, &pwriter, &all.removing).await?;
        let (narrow_project, narrow) = narrowed(&lane, state, &all).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "v1")?;
        let start = pinned(&world, "open", all.at(1)?)?;
        ok(writer.apply(world.starts(&start)?).await, "a unit starts")?;
        ok(writer.apply(step(&world, start.unit(), "closed")?).await, "the unit is in closed")?;
        ok(moves(&world, &writer, pwriter.wall(), &all.removing, fourth).await?, "v4 names closed: the move over v2 and v3 breaks no unit")?;
        let held = writer.blocking(moved_by(&world, narrow_project, &all.narrow, narrow)?, base::id::issue(), 0).await;
        if held == Err(Refusal::Kind(Rule::VersionRepeated)) { Ok(()) } else { Err(Failure::unrefused(&Refusal::Kind(Rule::VersionRepeated), &held).within("a version below the one held")) }
    })
}

// ---- enforced (bar 6) ----

#[test]
fn enforced_an_act_citing_a_version_the_wall_never_took_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 3)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (fresh_world, fresh_writer, _fresh_wall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        denied(writer.apply(world.starts(&pinned(&world, "open", all.at(1)?)?)?).await, &cause(Rule::UnitOfNoKindInForce), "no version taken yet")?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
        denied(writer.apply(world.starts(&pinned(&world, "open", all.at(2)?)?)?).await, &cause(Rule::UnitOfNoKindInForce), "v2 never taken")?;
        denied(writer.apply(world.starts(&pinned(&world, "open", all.at(3)?)?)?).await, &cause(Rule::UnitOfNoKindInForce), "v3 never taken")?;
        ok(writer.apply(world.starts(&pinned(&world, "open", all.at(1)?)?)?).await, "v1 is in force")?;
        // The project's own acts are enforced as the next version only; a move is not held to that.
        denied(fresh_writer.apply(carry(&fresh_world, &declared_by(&fresh_world, fresh_writer.wall(), all.at(2)?)?)?).await, &cause(Rule::VersionNotNext), "a project that declared nothing declares v2 before v1")
    })
}

#[test]
fn enforced_a_move_back_or_to_the_version_held_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 3)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let _second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        let third = declares(&lane.walls, &pworld, &pwriter, all.at(3)?).await?;
        ok(moves(&world, &writer, pwriter.wall(), all.at(3)?, third.clone()).await?, "move straight to v3")?;
        denied(moves(&world, &writer, pwriter.wall(), all.at(3)?, third).await?, &cause(Rule::VersionRepeated), "v3 again")?;
        denied(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, &cause(Rule::VersionRepeated), "back to v1")
    })
}

// ---- atomic (bar 7) ----

#[test]
fn atomic_a_move_is_whole_or_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 2)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let narrow = declares(&lane.walls, &pworld, &pwriter, &all.narrow).await?;
        let none = fact_rows(&lane, &writer).await?.len();
        ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
        let one = fact_rows(&lane, &writer).await?;
        // The six facts of the version and the declaring act the move holds (carried.rs).
        if one.len() != none + 7 {
            return Err(Failure::unequal("the fact rows once a move wrote its 7", &(none + 7), &one.len()));
        }
        let start = pinned(&world, "open", all.at(1)?)?;
        ok(writer.apply(world.starts(&start)?).await, "a unit starts")?;
        denied(moves(&world, &writer, pwriter.wall(), &all.narrow, narrow).await?, &cause(Rule::MoveBreaksUnit), "a breaking move")?;
        let (after, acts) = (fact_rows(&lane, &writer).await?, acts_of(&lane, &writer).await?.len());
        if after == one && acts == 1 { Ok(()) } else { Err(Failure::unequal("the fact rows and the carrying acts after a refused move", &(&one, 1_usize), &(&after, acts))) }
    })
}

// ---- isolated (bar 8) ----

#[test]
fn isolated_moving_one_wall_leaves_another_walls_record_unchanged() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 2)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world_a, writer_a) = business(&lane, state, &pwall).await?;
        let (world_b, writer_b) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        ok(moves(&world_b, &writer_b, pwriter.wall(), all.at(1)?, first.clone()).await?, "B moves v1")?;
        let before = (common::image(&lane.walls, &writer_b).await?, fact_rows(&lane, &writer_b).await?);
        ok(moves(&world_a, &writer_a, pwriter.wall(), all.at(1)?, first).await?, "A moves v1")?;
        ok(moves(&world_a, &writer_a, pwriter.wall(), all.at(2)?, second).await?, "A moves v2")?;
        let after = (common::image(&lane.walls, &writer_b).await?, fact_rows(&lane, &writer_b).await?);
        denied(writer_b.apply(world_b.starts(&pinned(&world_b, "open", all.at(2)?)?)?).await, &cause(Rule::UnitOfNoKindInForce), "B is still on v1")?;
        if before == after { Ok(()) } else { Err(Failure::unequal("wall B's record after wall A moved", &before, &after)) }
    })
}

// ---- concurrent (bar 9) ----

#[test]
fn concurrent_a_version_declared_in_the_project_while_a_wall_moves_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = Arc::new(versions(base::id::issue(), state, 21)?);
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let mut sealed = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let (pworld, world) = (Arc::new(pworld), Arc::new(world));
        for round in 1..=20_usize {
            let barrier = Arc::new(Barrier::new(2));
            let declaring = {
                let (walls, pworld, pwriter, all, barrier) = (Arc::clone(&lane.walls), Arc::clone(&pworld), pwriter.clone(), Arc::clone(&all), Arc::clone(&barrier));
                tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    declares(&walls, &pworld, &pwriter, all.at(round + 1)?).await
                })
            };
            let moving = {
                let (world, writer, all, barrier, project, held) = (Arc::clone(&world), writer.clone(), Arc::clone(&all), Arc::clone(&barrier), pwriter.wall(), sealed.clone());
                tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    ok(moves(&world, &writer, project, all.at(round)?, held).await?, "the move")
                })
            };
            sealed = declaring.await?.map_err(|failure| failure.within(&("round", round)))?;
            moving.await?.map_err(|failure| failure.within(&("round", round)))?;
        }
        let (declared, moved) = (acts_of(&lane, &pwriter).await?.len(), acts_of(&lane, &writer).await?.len());
        if declared == 21 && moved == 20 { Ok(()) } else { Err(Failure::unequal("the versions declared and the moves made, in the rows", &(21_usize, 20_usize), &(declared, moved))) }
    })
}

// ---- audited (bar 10) ----

#[test]
fn audited_each_move_and_each_declaration_names_its_agent() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 1)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world, writer) = business(&lane, state, &pwall).await?;
        let declaring = carry(&pworld, &declared_by(&pworld, pwriter.wall(), all.at(1)?)?)?;
        let declared = applied(pwriter.apply(declaring).await, "declare")?;
        let sealed = support::declared_by(&lane.walls, &pwriter, declared.transaction(), &common::sealer_of(pwriter.wall())).await?;
        let moved = applied(moves(&world, &writer, pwriter.wall(), all.at(1)?, sealed).await?, "move")?;
        for (who, by, tx) in [(&pworld, &pwriter, declared.transaction()), (&world, &writer, moved.transaction())] {
            let trigger = trigger_of(&lane.walls, by, tx).await?;
            let held = triggers(&lane.walls, by).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the act names", &(trigger, &held)))?;
            if named.agent() != who.agent {
                return Err(Failure::unequal("the agent the act names, the one that proved it", &who.agent, &named.agent()));
            }
        }
        Ok(())
    })
}

// ---- compatible (bar 12) ----

#[test]
fn compatible_a_wall_on_v1_keeps_writing_while_another_is_on_v2() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let state = attribute::issue();
        let all = versions(base::id::issue(), state, 2)?;
        let (pworld, pwriter, pwall) = project(&lane, state).await?;
        let (world_a, writer_a) = business(&lane, state, &pwall).await?;
        let (world_b, writer_b) = business(&lane, state, &pwall).await?;
        let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
        let second = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
        ok(moves(&world_a, &writer_a, pwriter.wall(), all.at(1)?, first.clone()).await?, "A on v1")?;
        ok(moves(&world_b, &writer_b, pwriter.wall(), all.at(1)?, first).await?, "B on v1")?;
        let (a, b) = (pinned(&world_a, "open", all.at(1)?)?, pinned(&world_b, "open", all.at(1)?)?);
        ok(writer_a.apply(world_a.starts(&a)?).await, "A starts a unit")?;
        ok(writer_b.apply(world_b.starts(&b)?).await, "B starts a unit")?;
        ok(moves(&world_b, &writer_b, pwriter.wall(), all.at(2)?, second).await?, "B moves to v2")?;
        ok(writer_a.apply(step(&world_a, a.unit(), "closed")?).await, "A, on v1, keeps writing")?;
        ok(writer_b.apply(step(&world_b, b.unit(), "closed")?).await, "B, on v2, judges the unit pinned to v1")?;
        ok(writer_b.apply(step(&world_b, b.unit(), "s1")?).await, "B, on v2, takes the step v2 added")?;
        denied(writer_a.apply(step(&world_a, a.unit(), "s1")?).await, &cause(Rule::StateStepNotAllowed), "A, on v1, refuses the step v2 added")
    })
}

// ---- load (bar 14) ----

/// Units are started as a developer's app starts them: each act holds as many units as the ceilings of one act allow (500 facts, and
/// a unit here states three: its state and its two pins), several callers have acts in flight together, and one move then
/// judges every unit of the kind. Setup and the move are timed apart.
async fn load_of(units: usize) -> Result<(), Failure> {
    const PER_ACT: usize = 166;
    const CALLERS: usize = 8;
    let lane = lane_of(8).await?;
    let state = attribute::issue();
    let all = versions(base::id::issue(), state, 2)?;
    let (pworld, pwriter, pwall) = project(&lane, state).await?;
    let (world, writer) = business(&lane, state, &pwall).await?;
    let first_sealed = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
    let second_sealed = declares(&lane.walls, &pworld, &pwriter, all.at(2)?).await?;
    ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first_sealed).await?, "move v1")?;
    let world = Arc::new(world);
    let first = all.at(1)?.clone();
    let made = Instant::now();
    let acts = units.div_ceil(PER_ACT);
    let mut callers = Vec::new();
    for caller in 0..CALLERS {
        let (writer, world, first) = (writer.clone(), Arc::clone(&world), first.clone());
        callers.push(tokio::spawn(async move {
            let mut each = caller;
            while each < acts {
                let from = each.checked_mul(PER_ACT).ok_or_else(|| Failure::overflow("the first unit of an act"))?;
                let here = PER_ACT.min(units.checked_sub(from).ok_or_else(|| Failure::overflow("the units left for an act"))?);
                let mut command = world.command("starts units", Vec::new())?;
                for _unit in 0..here {
                    command = command.starting(pinned(&world, "open", &first)?);
                }
                ok(writer.apply(command).await, "an act of starts")?;
                each = each.checked_add(CALLERS).ok_or_else(|| Failure::overflow("the next act of a caller"))?;
            }
            Ok::<(), Failure>(())
        }));
    }
    for caller in callers {
        caller.await??;
    }
    support::say!("load: setup, {units} units started in {acts} acts by {CALLERS} callers: {} ms", made.elapsed().as_millis());
    let began = Instant::now();
    let outcome = moves(&world, &writer, pwriter.wall(), all.at(2)?, second_sealed).await?;
    let elapsed = began.elapsed().as_millis();
    ok(outcome, "the move over the units")?;
    support::say!("load: the measured move, one act over {units} units of the kind in one wall: {elapsed} ms");
    Ok(())
}

#[test]
fn load_one_move_over_10000_units() -> Result<(), Failure> {
    run(load_of(10_000))
}

#[test]
fn load_one_move_over_100000_units() -> Result<(), Failure> {
    run(load_of(100_000))
}

// ---- the kind is a property of the unit (design.md section 4 and 4.7; founder: "kind in unit's property") ----

/// A wall that took version 1 of the kind and started one unit of it stating its state: the lane, the writer, the world and the unit.
async fn with_a_unit() -> Result<(Lane, Writer, World, Uuid), Failure> {
    let lane = lane().await?;
    let state = attribute::issue();
    let all = versions(base::id::issue(), state, 1)?;
    let (pworld, pwriter, pwall) = project(&lane, state).await?;
    let (world, writer) = business(&lane, state, &pwall).await?;
    let first = declares(&lane.walls, &pworld, &pwriter, all.at(1)?).await?;
    ok(moves(&world, &writer, pwriter.wall(), all.at(1)?, first).await?, "move v1")?;
    let start = pinned(&world, "open", all.at(1)?)?;
    ok(writer.apply(world.starts(&start)?).await, "a unit of the kind starts")?;
    Ok((lane, writer, world, start.unit()))
}

#[test]
fn correct_a_unit_holds_its_kind_and_version_once_in_its_start_row_and_states_no_fact_of_it() -> Result<(), Failure> {
    run(async {
        let (lane, writer, _world, unit) = with_a_unit().await?;
        let units: Vec<Start<Read>> = rows(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        let held = units.iter().find(|row| row.unit() == unit).map(|row| (row.under().name().to_owned(), row.under().version()));
        let facts: Vec<record::fact::FactRow<Read>> = rows(&lane.walls, &writer, store::record::fact::FactColumn::Table).await?;
        let stated = facts.iter().filter(|row| row.unit() == unit).count();
        if held == Some((String::from(KIND), 1)) && stated == 1 { Ok(()) } else { Err(Failure::unequal("the kind and version the start row holds, and the count of facts the unit states, its state alone", &(Some((KIND, 1_i32)), 1_usize), &(&held, stated))) }
    })
}

#[test]
fn immutable_a_start_row_whose_kind_was_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let (lane, writer, _world, unit) = with_a_unit().await?;
        let clean = lane.walls.verify(&writer, &Publication::Nothing).await?;
        if !clean.findings().is_empty() {
            return Err(Failure::standing("finding of a clean wall", clean.findings()));
        }
        let pool = PgPoolOptions::new().max_connections(2).connect(&lane.url).await?;
        let forged = Cell::Text(String::from("forged")).value();
        let mut update = Query::update();
        let statement = update
            .table(store::record::start::StartColumn::Table)
            .value(store::record::start::StartColumn::Kind, Expr::val(forged))
            .and_where(Expr::col(store::record::start::StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        pool.close().await;
        let report = lane.walls.verify(&writer, &Publication::Nothing).await?;
        if done.rows_affected() == 1 && !report.findings().is_empty() { Ok(()) } else { Err(Failure::unequal("the rows touched and the seal's findings", &(1_u64, "1 or more"), &(done.rows_affected(), report.findings()))) }
    })
}

#[test]
fn enforced_a_start_of_a_kind_the_wall_does_not_hold_is_refused_and_writes_no_unit() -> Result<(), Failure> {
    run(async {
        let (lane, writer, world, _unit) = with_a_unit().await?;
        let before: Vec<Start<Read>> = rows(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        let unheld = Shelf::<Entity>::of(base::id::issue()).declared("no such kind", entity(world.attribute, "open", &[("open", "closed")])?)?.1;
        let stranger = pinned(&world, "open", &unheld)?;
        denied(writer.apply(world.starts(&stranger)?).await, &cause(Rule::UnitOfNoKindInForce), "a unit of a kind the wall holds none of")?;
        let after: Vec<Start<Read>> = rows(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if after.len() == before.len() { Ok(()) } else { Err(Failure::unequal("the count of units after a refused start", &before.len(), &after.len())) }
    })
}
