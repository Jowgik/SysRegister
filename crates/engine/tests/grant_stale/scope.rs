//! G09, an act within its grant's limits (docs/design.md 4.3: "an amount is within a grant's limit"; 4.5): a grant carries a scope of
//! clauses, and an act called by it is refused, writing nothing, when it goes beyond one (JG1380 to JG1383). An empty scope is open.

use base::codec::Put;
use unit::records::Stateful;
use crate::common::{StaleWorld, Founded, Lane, World, applied, lane, ok, refused, denied, run, shown};
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use base::text;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::grant::{Clause, Clauses, refusal::ScopeRefusal};
use engine::writer::Clock;
use fixture::ProjectWall;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use record::path::Move;
use record::state::VersionRow;
use unit::records::{Entity, Sensitivity};
use unit::shelf::Shelf;
pub(crate) use fixture::shared::{number};
pub(crate) use fixture::carry::carry;

const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01);
const STRAY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c03);
const EXTRA: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c02);

fn beyond(refusal: ScopeRefusal) -> Cause {
    Cause::Scope(refusal)
}

fn limit(at_most: i64, world: &World) -> Clause {
    Clause::Moves { measure: world.measure, at_most }
}

/// The body of the two kinds of the tests: valued on both sides, in the world's measure, with the world's attribute and `EXTRA`.
fn kind_body(world: &World) -> Result<Entity, String> {
    Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .map(|entity| entity.valued(World::sides(true, true)))
        .and_then(|entity| entity.with(world.attribute, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(EXTRA, Sensitivity::NotSensitive))
        .and_then(|entity| entity.measuring(world.measure))
        .map_err(shown)
}

/// A start of a unit of the kind `kind`, a kind version the wall holds: its sides are the kind's, in its first state, stating its name
/// and `extra`.
fn start_of(world: &World, kind: &str, extra: i64) -> Result<Starting, String> {
    let open = FactValue::text(text::parse("open").map_err(shown)?).map_err(shown)?;
    let version = Shelf::<Entity>::of(Uuid::nil()).declared(kind, kind_body(world)?).map_err(shown)?.1;
    Ok(Starting::of_version(&version).map_err(shown)?
        .stating(FactAsk::new(STATE, open, Stance::Assert))
        .stating(world.fact("a name")?)
        .stating(FactAsk::new(EXTRA, FactValue::number(extra), Stance::Assert)))
}

/// A wall founded with its first agent holding Start, Declare and BeginKey open, State within `state` and Move within `moving`, with
/// two kinds of one shape, `Record` and `Other`, declared and moved to, and the attributes and the measure they name declared.
async fn scoped(world: World, state: Clauses, moving: Clauses) -> Result<(Lane, Founded), String> {
    let lane = lane().await?;
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let wall = found_lane(&lane, &defines, world, &[Operation::Start, Operation::Declare, Operation::BeginKey], vec![(Operation::State, state), (Operation::Move, moving)]).await?;
    let words = FactDeclaration::parse(&STATE.to_string(), &World::any_text()).map_err(shown)?;
    let numbers = FactDeclaration::parse(&EXTRA.to_string(), &StatedLimits::number(0, 1_000_000)).map_err(shown)?;
    let stray = FactDeclaration::parse(&STRAY.to_string(), &StatedLimits::number(0, 1_000_000)).map_err(shown)?;
    let taken = FactDeclaration::parse(&wall.world.attribute.to_string(), &World::any_text()).map_err(shown)?;
    let covers = [taken.clone(), words.clone(), numbers.clone(), stray.clone()];
    ok(pwriter.apply(project.declaring_for(&[taken, words.clone(), numbers.clone(), stray.clone()], wall.world.measure)?).await, "the project declares what its kinds name")?;
    ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(words)).declaring(Declare::Fact(numbers)).declaring(Declare::Fact(stray))).await, "declare")?;
    for kind in ["Record", "Other"] {
        let (_shelf, version) = Shelf::<Entity>::of(defines.wall()).declared(kind, kind_body(&wall.world)?).map_err(shown)?;
        let declared = defines.defines(&version, &covers).map_err(shown)?;
        let declared_act = applied(pwriter.apply(carry(&project, &declared)?).await, "the project declares the kind")?.transaction();
        let sealed = support::declared_by(&lane.walls, &pwriter, declared_act, &crate::common::sealer_of(pwriter.wall())).await?;
        let moved = defines.moved(&version, sealed, &covers).map_err(shown)?;
        ok(wall.writer.apply(carry(&wall.world, &moved)?).await, "the wall moves to the kind")?;
    }
    Ok((lane, wall))
}

/// The wall of `world` founded on `lane` under the project `defines` by `Lane::found_under` (design.md 4.7, 8: a project is a product
/// wall, and every consumer under it holds the project's version): its first agent holds `operations` open and the grants of `within`
/// each within its scope.
pub(crate) async fn found_lane(lane: &Lane, defines: &ProjectWall, mut world: World, operations: &[Operation], within: Vec<(Operation, Clauses)>) -> Result<Founded, String> {
    world.within = within;
    world.withheld = engine::grant::operations().filter(|operation| !operations.contains(operation)).collect();
    let writer = lane.found_under(defines, &mut world, Clock::System).await?;
    let agent = world.first_agent.clone().ok_or_else(|| String::from("the founded wall has no first agent"))?;
    let (founding, outcome) = (world.founding()?, world.founded()?);
    Ok(Founded { world, writer, agent, founding, outcome, project: None, defines: None })
}

/// A unit of `kind` started on `wall`, and its first version.
async fn unit_of(wall: &Founded, kind: &str, extra: i64) -> Result<(Starting, VersionRow<Read>), String> {
    let starting = start_of(&wall.world, kind, extra)?;
    let done = applied(wall.writer.apply(wall.world.command("start", Vec::new())?.starting(starting.clone())).await, "start a unit")?;
    let first = done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| String::from("no version of the started unit"))?;
    Ok((starting, first))
}

fn states(world: &World, unit: Uuid, ask: FactAsk) -> Result<Command, String> {
    Ok(world.command("states a fact", Vec::new())?.changing(Changing::new(unit).stating(ask)))
}

fn moves(world: &World, minor: i64, from: Uuid, to: Uuid) -> Result<Command, String> {
    let amount = base::amount::parse_minor(minor).map_err(shown)?;
    world.command("moves value", vec![Move::declared(world.measure, amount, from, to).map_err(shown)?])
}

#[test]
fn correct_a_kind_clause_lets_the_grant_reach_units_of_that_kind_and_refuses_units_of_another() -> Result<(), String> {
    run(async {
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Kind(String::from("Record"))), Clauses::open()).await?;
        let (record, _first) = unit_of(&wall, "Record", 1).await?;
        let (other, _second) = unit_of(&wall, "Other", 1).await?;
        ok(wall.writer.apply(states(&wall.world, record.unit(), wall.world.fact("one")?)?).await, "a unit of the kind the clause names")?;
        denied(wall.writer.apply(states(&wall.world, other.unit(), wall.world.fact("two")?)?).await, beyond(ScopeRefusal::KindOutside), "a unit of another kind")?;
        Ok(())
    })
}

#[test]
fn correct_a_fields_clause_lets_the_grant_state_the_attributes_named_and_refuses_another() -> Result<(), String> {
    run(async {
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Fields([EXTRA].into())), Clauses::open()).await?;
        let (record, _first) = unit_of(&wall, "Record", 1).await?;
        ok(wall.writer.apply(states(&wall.world, record.unit(), number(EXTRA, 2))?).await, "an attribute the clause names")?;
        denied(wall.writer.apply(states(&wall.world, record.unit(), wall.world.fact("two")?)?).await, beyond(ScopeRefusal::FieldOutside), "an attribute the clause does not name")?;
        Ok(())
    })
}

#[test]
fn correct_a_holds_clause_lets_the_grant_act_while_its_rule_holds_of_the_unit_after_the_act() -> Result<(), String> {
    run(async {
        let below = Guard::declared(Operand::Fact { holder: Holder::Unit, attribute: EXTRA, fact_type: FactType::Number }, Operator::LessThan, Operand::Constant(Value::fact(FactValue::number(100)))).map_err(shown)?;
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Holds(below)), Clauses::open()).await?;
        let (record, _first) = unit_of(&wall, "Record", 1).await?;
        ok(wall.writer.apply(states(&wall.world, record.unit(), number(EXTRA, 99))?).await, "a value the rule holds of")?;
        denied(wall.writer.apply(states(&wall.world, record.unit(), number(EXTRA, 100))?).await, beyond(ScopeRefusal::HoldsNot(operators::refusal::Refusal::MustBeLess)), "a value the rule does not hold of")?;
        Ok(())
    })
}

#[test]
fn correct_a_moves_clause_lets_the_grant_move_up_to_its_limit_and_refuses_one_unit_more() -> Result<(), String> {
    run(async {
        let world = World::new();
        let (_lane, wall) = scoped(world.clone(), Clauses::open(), Clauses::open().within(limit(100, &world))).await?;
        let (from, _a) = unit_of(&wall, "Record", 1).await?;
        let (to, _b) = unit_of(&wall, "Record", 1).await?;
        ok(wall.writer.apply(moves(&wall.world, 100, from.unit(), to.unit())?).await, "an amount at the limit")?;
        denied(wall.writer.apply(moves(&wall.world, 101, from.unit(), to.unit())?).await, beyond(ScopeRefusal::MovesOver), "an amount over the limit")?;
        Ok(())
    })
}

#[test]
fn correct_an_open_scope_limits_nothing_and_a_scope_of_two_clauses_names_the_first_one_the_act_breaks() -> Result<(), String> {
    run(async {
        // State is open here: the Record kind and the Other kind are both reached, any attribute is stated.
        let (_lane, wall) = scoped(World::new(), Clauses::open(), Clauses::open()).await?;
        let (other, _first) = unit_of(&wall, "Other", 1).await?;
        ok(wall.writer.apply(states(&wall.world, other.unit(), wall.world.fact("one")?)?).await, "an open scope")?;
        ok(wall.writer.apply(states(&wall.world, other.unit(), number(EXTRA, 7_000))?).await, "an open scope, another attribute")?;
        // A scope of a kind clause and a fields clause: an act that breaks both is refused by the first given.
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Kind(String::from("Record"))).within(Clause::Fields([EXTRA].into())), Clauses::open()).await?;
        let (other, _second) = unit_of(&wall, "Other", 1).await?;
        denied(wall.writer.apply(states(&wall.world, other.unit(), wall.world.fact("two")?)?).await, beyond(ScopeRefusal::KindOutside), "breaks the kind clause and the fields clause")?;
        let (record, _third) = unit_of(&wall, "Record", 1).await?;
        denied(wall.writer.apply(states(&wall.world, record.unit(), wall.world.fact("two")?)?).await, beyond(ScopeRefusal::FieldOutside), "breaks the fields clause only")?;
        ok(wall.writer.apply(states(&wall.world, record.unit(), number(EXTRA, 3))?).await, "within both clauses")?;
        Ok(())
    })
}

#[test]
fn ssot_the_scope_is_a_column_of_its_grants_own_row_and_reads_back_as_given() -> Result<(), String> {
    run(async {
        let world = World::new();
        let given = Clauses::open().within(Clause::Kind(String::from("Record"))).within(limit(5, &world)).within(Clause::Fields([EXTRA, STATE].into()));
        let (lane, wall) = scoped(world, given.clone(), Clauses::open()).await?;
        let grants: Vec<engine::grant::Row<Read>> = crate::common::rows(&lane.walls, &wall.writer, store::grant::Column::Table).await?;
        let state = grants.iter().find(|row| row.operation() == Operation::State).ok_or_else(|| String::from("no grant row for State"))?;
        if state.scope() != &given {
            return Err(format!("the row holds {:?}, want {given:?}", state.scope()));
        }
        let start = grants.iter().find(|row| row.operation() == Operation::Start).ok_or_else(|| String::from("no grant row for Start"))?;
        if start.scope().clauses().next().is_some() {
            return Err(String::from("a grant given no scope holds one"));
        }
        Ok(())
    })
}

#[test]
fn enforced_a_scope_limits_the_grant_it_belongs_to_and_no_other_and_the_kinds_judge_first() -> Result<(), String> {
    run(async {
        let world = World::new();
        // Move is limited to nothing at all; State is not: a limit on one grant is not a limit on another.
        let (_lane, wall) = scoped(world.clone(), Clauses::open(), Clauses::open().within(limit(0, &world))).await?;
        let (a, _first) = unit_of(&wall, "Record", 1).await?;
        let (b, _second) = unit_of(&wall, "Record", 1).await?;
        ok(wall.writer.apply(states(&wall.world, a.unit(), wall.world.fact("one")?)?).await, "State is not held to the Move grant's scope")?;
        denied(wall.writer.apply(moves(&wall.world, 1, a.unit(), b.unit())?).await, beyond(ScopeRefusal::MovesOver), "Move is held to its own scope")?;
        // The scope is judged after the kinds: an act that breaks a kind's check and a clause is refused by the kind's own code.
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Fields([EXTRA].into())), Clauses::open()).await?;
        let (record, _third) = unit_of(&wall, "Record", 1).await?;
        let stray = FactAsk::new(STRAY, FactValue::number(1), Stance::Assert);
        let got = wall.writer.apply(states(&wall.world, record.unit(), stray)?).await;
        match got {
            Ok(engine::outcome::Outcome::Refused(done)) if matches!(done.cause(), Cause::Kind(_)) => Ok(()),
            other => Err(format!("an attribute the kind does not describe: want a kind's refusal, got {other:?}")),
        }
    })
}

#[test]
fn atomic_an_act_beyond_its_scope_writes_nothing_of_what_it_asks() -> Result<(), String> {
    run(async {
        let world = World::new();
        let (lane, wall) = scoped(world.clone(), Clauses::open(), Clauses::open().within(limit(10, &world))).await?;
        let (a, _first) = unit_of(&wall, "Record", 1).await?;
        let (b, _second) = unit_of(&wall, "Record", 1).await?;
        let before = crate::common::count(&lane.walls, &wall.writer, store::record::value::HoldingColumn::Table).await?;
        denied(wall.writer.apply(moves(&wall.world, 11, a.unit(), b.unit())?).await, beyond(ScopeRefusal::MovesOver), "an amount over the limit")?;
        let after = crate::common::count(&lane.walls, &wall.writer, store::record::value::HoldingColumn::Table).await?;
        let paths = crate::common::count(&lane.walls, &wall.writer, store::transaction::path::Column::Table).await?;
        if before != after || paths != 0 {
            return Err(format!("holdings were {before} before and {after} after, and {paths} paths are in the record, want none moved"));
        }
        ok(wall.writer.apply(moves(&wall.world, 10, a.unit(), b.unit())?).await, "the same act within the limit")?;
        Ok(())
    })
}

#[test]
fn audited_an_act_beyond_its_scope_is_recorded_as_a_refused_transaction_with_its_code() -> Result<(), String> {
    run(async {
        let world = World::new();
        let (lane, wall) = scoped(world.clone(), Clauses::open(), Clauses::open().within(limit(10, &world))).await?;
        let (a, _first) = unit_of(&wall, "Record", 1).await?;
        let (b, _second) = unit_of(&wall, "Record", 1).await?;
        let over = moves(&wall.world, 11, a.unit(), b.unit())?;
        let transaction = over.transaction();
        let done = refused(wall.writer.apply(over).await, beyond(ScopeRefusal::MovesOver), "an amount over the limit")?;
        if done.cause().code() != "JG1383" {
            return Err(format!("the refusal's code is {}, want JG1383", done.cause().code()));
        }
        let headers: Vec<transaction::Header<Cause, Read>> = crate::common::rows(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        let recorded = headers.iter().find(|header| header.id() == transaction).ok_or_else(|| String::from("the refused transaction is not recorded"))?;
        if recorded.outcome() != transaction::outcome::Outcome::Refused(beyond(ScopeRefusal::MovesOver)) {
            return Err(format!("the record holds {:?}", recorded.outcome()));
        }
        let act = crate::common::act_node(&lane.walls, &wall.writer, transaction).await?;
        if act.called() != action::operation::Called::One(Operation::Move) {
            return Err(format!("the act node records {:?}, want the operation the act called, Move", act.called()));
        }
        Ok(())
    })
}

#[test]
fn deterministic_a_scope_reads_back_from_its_text_and_a_stored_founding_keeps_it_and_its_hash_signs_it() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let mut world = World::new();
        // The founding moves to the agent kind carrying its project's sealed declaring act, as every founding of these tests does.
        crate::common::under_project(&lane, &mut world).await?;
        let below = Guard::declared(Operand::Fact { holder: Holder::Unit, attribute: EXTRA, fact_type: FactType::Number }, Operator::LessThan, Operand::Constant(Value::fact(FactValue::number(100)))).map_err(shown)?;
        let given = Clauses::open().within(Clause::Kind(String::from("Record"))).within(Clause::Fields([EXTRA, STATE].into())).within(Clause::Holds(below)).within(limit(5, &world));
        if Clauses::decode(&given.encode()).map_err(shown)? != given || Clauses::decode(&given.encode()).map_err(shown)?.encode() != given.encode() {
            return Err(String::from("a scope does not read back as it was written"));
        }
        // Bytes that are no scope: none; a count of one and no clause; a clause of case 9, which names none; a kind clause whose name is
        // cut short; a kind clause whose name holds fewer bytes than its count says.
        let mut one = Vec::new();
        one.count(1);
        let mut no_clause = one.clone();
        no_clause.number(9);
        let mut cut = one.clone();
        cut.number(1);
        cut.count(5);
        cut.push(b'1');
        let mut short = one.clone();
        short.number(1);
        short.count(5);
        short.extend_from_slice(b"ab");
        for malformed in [Vec::new(), one, no_clause, cut, short] {
            if Clauses::decode(&malformed).is_ok() {
                return Err(format!("{malformed:?} reads as a scope"));
            }
        }
        // The founding command, with the scope and without it: stored, read back, the same hash; and the two hash apart.
        world.first_agent_of()?;
        world.withheld = engine::grant::operations().collect();
        let founding = |scope: Clauses| -> Result<Command, String> {
            let mut scoped = world.clone();
            scoped.within = vec![(Operation::State, scope)];
            scoped.founds()
        };
        let (scoped_command, open_command) = (founding(given)?, founding(Clauses::open())?);
        let back = engine::command::Command::decode(&engine::command::Command::encode(&scoped_command).map_err(shown)?).map_err(shown)?;
        if back.hash().map_err(shown)? != scoped_command.hash().map_err(shown)? {
            return Err(String::from("the founding read back hashes differently from the founding stored"));
        }
        if scoped_command.hash().map_err(shown)? == open_command.hash().map_err(shown)? {
            return Err(String::from("a founding hashes the same with a scope and without one"));
        }
        if engine::command::Command::encode(&back).map_err(shown)? != engine::command::Command::encode(&scoped_command).map_err(shown)? {
            return Err(String::from("the founding read back stores as other bytes"));
        }
        Ok(())
    })
}

#[test]
fn concurrent_an_act_within_its_scope_and_an_act_beyond_it_race_and_each_gets_its_own_outcome_in_twenty_repeats() -> Result<(), String> {
    run(async {
        let world = World::new();
        let (_lane, wall) = scoped(world.clone(), Clauses::open(), Clauses::open().within(limit(10, &world))).await?;
        for repeat in 0..20 {
            let (a, _first) = unit_of(&wall, "Record", 1).await?;
            let (b, _second) = unit_of(&wall, "Record", 1).await?;
            let gate = std::sync::Arc::new(tokio::sync::Barrier::new(2));
            let mut racers = Vec::new();
            for amount in [10, 11] {
                let (writer, command, gate) = (wall.writer.clone(), moves(&wall.world, amount, a.unit(), b.unit())?, std::sync::Arc::clone(&gate));
                racers.push(tokio::spawn(async move {
                    let _wait = gate.wait().await;
                    writer.apply(command).await
                }));
            }
            let mut heard = Vec::new();
            for racer in racers {
                heard.push(match racer.await.map_err(shown)? {
                    Ok(engine::outcome::Outcome::Applied(_)) => "applied",
                    Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == beyond(ScopeRefusal::MovesOver) => "beyond",
                    Ok(engine::outcome::Outcome::Repeated(done)) if done.cause() == beyond(ScopeRefusal::MovesOver) => "beyond",
                    other => return Err(format!("repeat {repeat}: {other:?}")),
                });
            }
            heard.sort_unstable();
            if heard != vec!["applied", "beyond"] {
                return Err(format!("repeat {repeat}: the acts within and beyond the scope came to {heard:?}, want applied and beyond"));
            }
        }
        Ok(())
    })
}

/// The grant rows of `wall` as printed text, so two images compare.
async fn grants_of(lane: &Lane, wall: &Founded) -> Result<Vec<String>, String> {
    let rows: Vec<engine::grant::Row<Read>> = crate::common::rows(&lane.walls, &wall.writer, store::grant::Column::Table).await?;
    let mut image: Vec<String> = rows.iter().map(|row| format!("{row:?}")).collect();
    image.sort();
    Ok(image)
}

#[test]
fn immutable_acts_inside_and_beyond_a_scope_change_no_grant_row() -> Result<(), String> {
    run(async {
        let world = World::new();
        let (lane, wall) = scoped(world.clone(), Clauses::open().within(Clause::Fields([EXTRA].into())), Clauses::open().within(limit(10, &world))).await?;
        let (a, _first) = unit_of(&wall, "Record", 1).await?;
        let (b, _second) = unit_of(&wall, "Record", 1).await?;
        let before = grants_of(&lane, &wall).await?;
        ok(wall.writer.apply(states(&wall.world, a.unit(), number(EXTRA, 2))?).await, "within")?;
        denied(wall.writer.apply(states(&wall.world, a.unit(), wall.world.fact("x")?)?).await, beyond(ScopeRefusal::FieldOutside), "beyond")?;
        denied(wall.writer.apply(moves(&wall.world, 11, a.unit(), b.unit())?).await, beyond(ScopeRefusal::MovesOver), "beyond the amount")?;
        if before != grants_of(&lane, &wall).await? {
            return Err(String::from("a grant row is not as it was after the acts"));
        }
        Ok(())
    })
}

#[test]
fn connected_a_kind_clause_naming_a_kind_the_wall_does_not_hold_reaches_no_unit() -> Result<(), String> {
    run(async {
        let (_lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Kind(String::from("Nowhere"))), Clauses::open()).await?;
        let (record, _first) = unit_of(&wall, "Record", 1).await?;
        denied(wall.writer.apply(states(&wall.world, record.unit(), wall.world.fact("one")?)?).await, beyond(ScopeRefusal::KindOutside), "a kind no unit of the wall is")?;
        Ok(())
    })
}

#[test]
fn isolated_the_scope_of_one_wall_is_not_read_for_another_wall_of_the_same_database() -> Result<(), String> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let limited = limited_wall(&lane, world.clone(), Clauses::open().within(limit(10, &world))).await?;
        let free = limited_wall(&lane, World::new(), Clauses::open()).await?;
        let (a, _first) = unit_of(&limited, "Record", 1).await?;
        let (b, _second) = unit_of(&limited, "Record", 1).await?;
        let (c, _third) = unit_of(&free, "Record", 1).await?;
        let (d, _fourth) = unit_of(&free, "Record", 1).await?;
        denied(limited.writer.apply(moves(&limited.world, 11, a.unit(), b.unit())?).await, beyond(ScopeRefusal::MovesOver), "the wall with a limit")?;
        ok(free.writer.apply(moves(&free.world, 11, c.unit(), d.unit())?).await, "the same amount on the wall with none")?;
        Ok(())
    })
}

/// A wall on `lane` whose Move grant is within `moving`, with the kinds as `scoped` declares them.
async fn limited_wall(lane: &Lane, world: World, moving: Clauses) -> Result<Founded, String> {
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let wall = found_lane(lane, &defines, world, &[Operation::Start, Operation::Declare, Operation::BeginKey, Operation::State], vec![(Operation::Move, moving)]).await?;
    let words = FactDeclaration::parse(&STATE.to_string(), &World::any_text()).map_err(shown)?;
    let numbers = FactDeclaration::parse(&EXTRA.to_string(), &StatedLimits::number(0, 1_000_000)).map_err(shown)?;
    let taken = FactDeclaration::parse(&wall.world.attribute.to_string(), &World::any_text()).map_err(shown)?;
    let covers = [taken.clone(), words.clone(), numbers.clone()];
    ok(pwriter.apply(project.declaring_for(&[taken, words.clone(), numbers.clone()], wall.world.measure)?).await, "the project declares what its kinds name")?;
    ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(words)).declaring(Declare::Fact(numbers))).await, "declare")?;
    let body = Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .map(|entity| entity.valued(World::sides(true, true)))
        .and_then(|entity| entity.with(wall.world.attribute, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(EXTRA, Sensitivity::NotSensitive))
        .and_then(|entity| entity.measuring(wall.world.measure))
        .map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(defines.wall()).declared("Record", body).map_err(shown)?;
    let declared = defines.defines(&version, &covers).map_err(shown)?;
    let declared_act = applied(pwriter.apply(carry(&project, &declared)?).await, "the project declares the kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared_act, &crate::common::sealer_of(pwriter.wall())).await?;
    let moved = defines.moved(&version, sealed, &covers).map_err(shown)?;
    ok(wall.writer.apply(carry(&wall.world, &moved)?).await, "the wall moves to the kind")?;
    Ok(wall)
}

#[test]
fn private_a_refused_act_beyond_its_scope_leaves_no_fact_it_stated_in_the_record() -> Result<(), String> {
    run(async {
        let (lane, wall) = scoped(World::new(), Clauses::open().within(Clause::Fields([EXTRA].into())), Clauses::open()).await?;
        let (record, _first) = unit_of(&wall, "Record", 1).await?;
        let before = crate::common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        denied(wall.writer.apply(states(&wall.world, record.unit(), wall.world.fact("a-personal-name-nobody-keeps")?)?).await, beyond(ScopeRefusal::FieldOutside), "an attribute outside the scope")?;
        let after = crate::common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        let facts: Vec<transaction::fact::Row<'static, Read>> = crate::common::rows(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        if before != after || facts.iter().any(|row| format!("{row:?}").contains("a-personal-name-nobody-keeps")) {
            return Err(format!("transaction facts were {before} and are {after}, or one holds what the refused act stated"));
        }
        Ok(())
    })
}

fn host_load() -> Result<String, String> {
    let report = std::fs::read_to_string("/proc/loadavg").map_err(shown)?;
    Ok(report.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
}

#[test]
fn load_scoped_acts_of_every_clause_against_open_acts_over_walls_of_a_thousand_units() -> Result<(), String> {
    run(async {
        use std::io::Write;
        let below = Guard::declared(Operand::Fact { holder: Holder::Unit, attribute: EXTRA, fact_type: FactType::Number }, Operator::LessThan, Operand::Constant(Value::fact(FactValue::number(1_000_000)))).map_err(shown)?;
        let world = World::new();
        let every = Clauses::open().within(Clause::Kind(String::from("Record"))).within(Clause::Fields([EXTRA].into())).within(Clause::Holds(below));
        let (_lane, limited) = scoped(world, every, Clauses::open()).await?;
        let (_open_lane, free) = scoped(World::new(), Clauses::open(), Clauses::open()).await?;
        let mut figures = Vec::new();
        for (name, wall) in [("scoped, four clauses", &limited), ("open", &free)] {
            let mut units = Vec::new();
            for _each in 0..1_000 {
                units.push(unit_of(wall, "Record", 1).await?.0.unit());
            }
            let begun = std::time::Instant::now();
            for (step, unit) in (0_i64..).zip(&units) {
                ok(wall.writer.apply(states(&wall.world, *unit, number(EXTRA, step + 2))?).await, "an act within the scope")?;
            }
            figures.push((name, begun.elapsed()));
        }
        for (name, took) in figures {
            writeln!(std::io::stdout(), "G09 load: 1000 state acts on a wall with a {name} grant in {:.0} ms ({:.0} a second); host load average {}", took.as_secs_f64() * 1000.0, 1000.0 / took.as_secs_f64(), host_load()?).map_err(shown)?;
        }
        Ok(())
    })
}
