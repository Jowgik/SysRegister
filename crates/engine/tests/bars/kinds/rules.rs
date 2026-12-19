//! The rules of each kind (correctness, bar 5), each with its good case beside its refusal, so a refusal cannot pass for the
//! wrong reason. The kind judges what it is given (a pure function of the `unit` crate); the real writer applies the acts the
//! good cases make and refuses what the wall holds (a fact of an attribute no declaration stands for, a holding the sides of
//! the unit do not allow, a grant the agent does not hold). Where the writer holds a rule the kind does not, the test says so.

use unit::records::Stateful;
use super::{Data, Kit, declarations_with_note, designed, kit};
use engine::kind_rules::act_plan::{ActPlan, Acting, Under};
use engine::kind_rules::kinds::{Held, HeldKind, WallKinds};
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use crate::agent_grants::{Agent, is_not_granted};
use crate::common::{Mounting as _, World, applied, denied, image, ok, rows, run, shown};
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, FactAsk, Starting};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::kinds::Failure;
use node::change::Change;
use node::link::{Beginning, Meeting};
use node::roster::Roster;
use base::id as attribute;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use record::value::{Permit, Sides};
use std::collections::{BTreeMap, BTreeSet};
use store::node::change::Column as MembershipColumn;
use unit::membership::{Count, Direction, Membership, Node, Stating};
use unit::operations::{self, Bound};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf, Version};
use unit::transactions::{Effect, Part, Transaction};

fn text(stated: &str) -> Result<FactValue, String> {
    FactValue::text(stated).map_err(shown)
}

fn kind_is(got: Result<Starting, Failure>, want: KindRefusal, what: &str) -> Result<(), String> {
    match got {
        Err(Failure::Kind(refusal)) if refusal == want => Ok(()),
        other => Err(format!("{what}: want {want:?} ({}), got {other:?}", want.code())),
    }
}

fn entity(kit: &Kit) -> Result<Entity, String> {
    Entity::new(kit.world.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(kit.note, Sensitivity::NotSensitive).map_err(shown)?.then("open", "closed").map_err(shown)
}

/// The wall's kinds holding `version`, built as the wall holds a declaration, so the judge reads the kind from an act's plan.
fn wall_kinds(wall: Uuid, version: &Version<Entity>) -> Result<WallKinds, String> {
    let held = Held::stored(<Entity as Body>::CLASS.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    WallKinds::of(wall).declared(&Declaration::of(wall, base::id::issue(), held)).map_err(shown)
}

/// The data wall holds `version`: the project declares it, and the wall moves to it carrying the project's sealed act.
async fn holds<B: unit::shelf::Body>(kit: &Kit, data: &Data, version: &Version<B>) -> Result<(), String> {
    kit.defined(version, &declarations_with_note(&kit.world, kit.note)?, "declares the kind").await?;
    data.moves(kit, version, &declarations_with_note(&data.world, kit.note)?, "moves to the kind").await
}

/// The fact record kind of the kit, declared by an act, and the version the data wall holds.
async fn entity_in_force(kit: &Kit, data: &Data) -> Result<Version<Entity>, String> {
    let (_shelf, version) = Shelf::<Entity>::of(kit.writer.wall()).declared("kind alpha", entity(kit)?).map_err(shown)?;
    holds(kit, data, &version).await?;
    Ok(version)
}

fn facts(kit: &Kit, state: &str) -> Result<BTreeMap<Uuid, FactValue>, String> {
    Ok(BTreeMap::from([(kit.world.attribute, text(state)?), (kit.note, text("a note")?)]))
}

/// The name and version a unit's start row holds its kind by.
async fn pinned(kit: &Kit, data: &Data, unit: Uuid) -> Result<(String, i64), String> {
    let all: Vec<record::start::Start<Read>> = rows(&kit.lane.walls, &data.writer, store::record::start::StartColumn::Table).await?;
    let start = all.iter().find(|row| row.unit() == unit).ok_or_else(|| String::from("the unit has no start row"))?;
    Ok((start.under().name().to_owned(), start.under().version()))
}

#[test]
fn correct_entity_a_start_and_a_step_are_judged_by_the_kind_then_applied_by_the_writer() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let version = entity_in_force(&kit, &data).await?;
        let good = engine::command::Starting::of_entity(&version, &facts(&kit, "open")?).map_err(shown)?;
        let unit = good.unit();
        ok(data.writer.apply(data.world.starts(&good)?).await, "a unit that starts in the kind's first state")?;
        let at = pinned(&kit, &data, unit).await?;
        if at != (String::from("kind alpha"), 1) {
            return Err(format!("the unit is pinned to {at:?}, not to version 1 of its kind"));
        }
        kind_is(engine::command::Starting::of_entity(&version, &facts(&kit, "closed")?), KindRefusal::StartStateWrong, "a start in a state that is not the first")?;
        kind_is(engine::command::Starting::of_entity(&version, &BTreeMap::from([(kit.note, text("only a note")?)])), KindRefusal::StateMissing, "a start with no state fact")?;
        kind_is(
            engine::command::Starting::of_entity(&version, &BTreeMap::from([(kit.world.attribute, text("open")?), (attribute::issue(), text("x")?)])),
            KindRefusal::AttributeNotInKind,
            "a fact of an attribute the kind does not describe",
        )?;
        let step = engine::command::Changing::of_step(&version, unit, "open", "closed").map_err(shown)?;
        ok(data.writer.apply(data.world.command("closes the unit", Vec::new())?.changing(step)).await, "a step the kind names")?;
        match (engine::command::Changing::of_step(&version, unit, "closed", "open"), engine::command::Changing::of_step(&version, unit, "open", "open")) {
            (Err(Failure::Kind(KindRefusal::TransitionRefused)), Err(Failure::Kind(KindRefusal::TransitionRefused))) => {}
            other => return Err(format!("steps the kind does not name: want TransitionRefused twice, got {other:?}")),
        }
        // The wall's own declarations are the second line: a fact the kind never saw is refused by the writer.
        let undeclared = Changing::new(unit).stating(FactAsk::new(attribute::issue(), text("x")?, Stance::Assert));
        denied(
            data.writer.apply(data.world.command("states a fact of no declaration", Vec::new())?.changing(undeclared)).await,
            Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
            "the writer refuses a fact of an attribute the wall never declared, kind or no kind",
        )
    })
}

#[test]
fn correct_entity_with_measures_balances_every_act_declares_its_sides_and_refuses_value_without_them_jg1236() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let sides = Sides::declare(Permit::Allowed, Permit::Refused);
        let valued = entity(&kit)?.valued(sides).measuring(kit.world.measure).map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(kit.writer.wall()).declared("kind beta", valued).map_err(shown)?;
        let data = kit.data().await?;
        holds(&kit, &data, &version).await?;
        // An entity declares its measures and sides without losing a property of its facts and state: every refusal stays.
        kind_is(engine::command::Starting::of_entity(&version, &facts(&kit, "closed")?), KindRefusal::StartStateWrong, "the first state, held by an entity with measures")?;
        kind_is(engine::command::Starting::of_entity(&version, &BTreeMap::from([(kit.note, text("n")?)])), KindRefusal::StateMissing, "the state fact, held by an entity with measures")?;
        let good = engine::command::Starting::of_entity(&version, &facts(&kit, "open")?).map_err(shown)?;
        let unit = good.unit();
        ok(data.writer.apply(data.world.starts(&good)?).await, "a value unit started under the kind")?;
        // Value: every act's legs sum to zero in the kind's measures, judged by the wall's kinds from the act's plan.
        let wall = kit.writer.wall();
        let one = base::id::issue();
        let declared = wall_kinds(wall, &version)?;
        let pin = Under::of(version.name(), version.version()).map_err(shown)?;
        declared
            .judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, kit.world.measure, -5).leg(one, kit.world.measure, 5))
            .map_err(|cause| format!("balanced legs: refused with {}", cause.code()))?;
        // No measures declared: every value move is refused with its own code, beside the entity that declares them.
        let undeclared = entity(&kit)?;
        let (_unvalued_shelf, unvalued) = Shelf::<Entity>::of(wall).declared("kind unvalued", undeclared.clone()).map_err(shown)?;
        let unvalued_kinds = wall_kinds(wall, &unvalued)?;
        let unvalued_pin = Under::of(unvalued.name(), unvalued.version()).map_err(shown)?;
        match (
            unvalued_kinds.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, unvalued_pin.clone()).leg(one, kit.world.measure, -5)),
            unvalued_kinds.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, unvalued_pin.clone())),
            undeclared.clone().measuring(kit.world.measure),
        ) {
            (Err(Cause::Kind(Rule::Unit(KindRefusal::ValueNotDeclared))), Ok(()), Err(KindRefusal::ValueNotDeclared)) => {}
            other => return Err(format!("an entity declaring no measures: want a value move refused JG1236, got {other:?}")),
        }
        let elsewhere = attribute::issue();
        match (
            declared.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, kit.world.measure, 5)),
            declared.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, elsewhere, 5)),
        ) {
            (Err(Cause::Kind(Rule::LegsNotBalanced)), Err(Cause::Kind(Rule::Unit(KindRefusal::MeasureNotInKind)))) => {}
            other => return Err(format!("legs that do not balance or leave the kind's measures: got {other:?}")),
        }
        // The sides the kind declares are the unit's: it may owe and may not hold, and the writer holds it to them.
        let treasury = data.world.treasury()?;
        denied(
            data.writer.apply(data.world.command("gives the unit value", vec![data.world.path(5, treasury, unit)?])?).await,
            Cause::Record(RecordRefusal::HoldingAboveZero),
            "a unit of a kind that may not hold",
        )?;
        ok(data.writer.apply(data.world.command("the unit owes", vec![data.world.path(5, unit, treasury)?])?).await, "a unit of a kind that may owe")?;
        let holdings = image(&kit.lane.walls, &data.writer).await?.holdings;
        if holdings.iter().any(|row| row.contains(&unit.to_string())) { Ok(()) } else { Err(String::from("the unit's debt left no holding row")) }
    })
}

/// The seven lines of the Fano plane over seven points: seven members, seven nodes, three of each way.
const FANO: [[usize; 3]; 7] = [[0, 1, 2], [0, 3, 4], [0, 5, 6], [1, 3, 5], [1, 4, 6], [2, 3, 6], [2, 4, 5]];

fn at(units: &[Starting], index: usize) -> Result<&Starting, String> {
    units.get(index).ok_or_else(|| format!("no unit {index}"))
}

/// The held members of each node as the kind's judge takes them: each node `open`, each member in the state `member`.
fn judged(held: &BTreeMap<Uuid, BTreeSet<Uuid>>) -> BTreeMap<Uuid, Node> {
    held.iter().map(|(node, members)| (*node, members.iter().fold(Node::in_state("open"), |node, member| node.with(*member, "member")))).collect()
}

async fn held_by(kit: &Kit, data: &Data, nodes: &[Uuid]) -> Result<BTreeMap<Uuid, BTreeSet<Uuid>>, String> {
    let changes: Vec<Change<Read>> = rows(&kit.lane.walls, &data.writer, MembershipColumn::Table).await?;
    let roster = Roster::from_latest(data.writer.wall(), &changes).map_err(shown)?;
    Ok(nodes.iter().map(|node| (*node, match roster.members(*node) { node::roster::Joined::Ever(members) => members.iter().map(|member| member.id()).collect(), node::roster::Joined::Never => BTreeSet::new() })).collect())
}

async fn started(data: &Data, how_many: usize) -> Result<Vec<Starting>, String> {
    let mut units = Vec::new();
    for _unit in 0..how_many {
        let starting = data.world.valued_starting(World::sides(true, true))?;
        ok(data.writer.apply(data.world.starts(&starting)?).await, "a unit started")?;
        units.push(starting);
    }
    Ok(units)
}

#[test]
fn correct_membership_the_writers_nodes_hold_the_designs_counts_exactly_on_both_sides() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let units = started(&data, 7).await?;
        let mut nodes = Vec::new();
        for line in FANO {
            let [a, b, c] = line;
            let begins = data.world.command("a line begun", Vec::new())?;
            let node = Beginning::by(data.writer.wall(), begins.transaction(), 0, at(&units, a)?, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(at(&units, b)?).with(at(&units, c)?);
            ok(data.writer.apply(begins.beginning(node.clone())).await, "a line of three points begun")?;
            nodes.push(node.node());
        }
        let design = designed(data.world.state_attribute(), kit.note, 3, 3, Direction::Nested).map_err(shown)?;
        let held = held_by(&kit, &data, &nodes).await?;
        design.admits(&judged(&held)).map_err(shown)?;
        // The refusals beside the good case: the writer allows a fourth point to join a line, the kind judges the counts.
        let first = nodes.first().ok_or_else(|| String::from("no line"))?;
        let intruder = at(&units, 6)?.unit();
        let mut crowded = held.clone();
        if let Some(members) = crowded.get_mut(first) {
            let _new = members.insert(intruder);
        }
        let results = (design.admits(&judged(&crowded)), Membership::stating(base::id::issue(), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat).and_then(|stating| stating.rule("open", "member", Count::between(1, 1)?, Count::at_most(0))).and_then(Stating::declared));
        if results.0 == Err(KindRefusal::NodeSizeWrong) && results.1 == Err(KindRefusal::DesignInconsistent) {
            Ok(())
        } else {
            Err(format!("a node of four, a pair whose node side requires one and whose member side allows none: got {results:?}"))
        }
    })
}

#[test]
fn correct_membership_nesting_gives_direction_the_special_member_beside_the_inner_node() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let units = started(&data, 3).await?;
        let (special, one, two) = (at(&units, 0)?, at(&units, 1)?, at(&units, 2)?);
        let begins_inner = data.world.command("the inner node begun", Vec::new())?;
        let inner = Beginning::by(data.writer.wall(), begins_inner.transaction(), 0, one, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(two);
        ok(data.writer.apply(begins_inner.beginning(inner.clone())).await, "the inner node")?;
        let begins_outer = data.world.command("the outer node begun", Vec::new())?;
        let outer = Beginning::by(data.writer.wall(), begins_outer.transaction(), 0, special, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&inner);
        ok(data.writer.apply(begins_outer.beginning(outer.clone())).await, "the outer node")?;
        let held = held_by(&kit, &data, &[inner.node(), outer.node()]).await?;
        let inner_set = held.get(&inner.node()).ok_or_else(|| String::from("no inner node"))?;
        let outer_set = held.get(&outer.node()).ok_or_else(|| String::from("no outer node"))?;
        let nested = designed(kit.world.state_attribute(), kit.note, 2, 2, Direction::Nested).map_err(shown)?;
        let flat = designed(kit.world.state_attribute(), kit.note, 2, 2, Direction::Flat).map_err(shown)?;
        nested.directed(special.unit(), outer_set, inner.node(), inner_set).map_err(shown)?;
        let wrong = nested.directed(one.unit(), outer_set, inner.node(), inner_set);
        let none = flat.directed(special.unit(), outer_set, inner.node(), inner_set);
        if wrong == Err(KindRefusal::NestingBroken) && none == Err(KindRefusal::NestingBroken) {
            Ok(())
        } else {
            Err(format!("direction by nesting: a member that is not the special one, and a flat kind: got {wrong:?} and {none:?}"))
        }
    })
}

async fn ungranted(data: &Data) -> Result<Agent, String> {
    let reader = Agent::new(&data.world, "the reader")?;
    ok(data.writer.apply(data.world.starts(&reader.unit)?).await, "an agent started")?;
    ok(data.writer.apply(data.world.command("an agent's key", Vec::new())?.beginning_key(reader.key_naming(&data.world, reader.id())?.public())).await, "its key begun")?;
    Ok(reader)
}

#[test]
fn correct_operation_a_call_expands_to_its_steps_and_the_grant_it_needs_is_the_writers() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let account = crate::common::AGENT;
        let start = |facts: &[(Uuid, &str)]| Bound::start("unit", account, facts).map_err(shown);
        let kind = operations::Operation::declared(&[("note", unit::operations::ParameterType::Fact(FactType::Text))], Operation::Start, vec![start(&[(kit.world.attribute, "note")])?], &[]).map_err(shown)?;
        let expanded = kind.call(&[("note", text("a note")?)]).map_err(shown)?;
        let (step, argument) = match expanded.as_slice() {
            [operations::Part::Start { facts, .. }] => (action::operation::Operation::Start, facts.first().map(|(_attribute, value)| value.clone()).ok_or_else(|| String::from("a step lost its argument"))?),
            other => return Err(format!("one step expected, got {other:?}")),
        };
        if step != Operation::Start || kind.grant() != Operation::Start {
            return Err(String::from("the expansion or the grant is not the one declared"));
        }
        let data = kit.data().await?;
        let starting = data.world.valued_start(World::sides(true, true))?.stating(data.world.active()?).stating(FactAsk::new(data.world.attribute, argument, Stance::Assert));
        let reader = ungranted(&data).await?;
        let got = data.writer.apply(reader.command(&data.world, "calls the operation without its grant", Vec::new())?.starting(starting.clone())).await;
        if !is_not_granted(&got) {
            return Err(format!("an agent without the grant the operation needs: {got:?}"));
        }
        let _done = applied(data.writer.apply(data.world.starts(&starting)?).await, "the first agent holds the grant, so the expansion applies")?;
        let calls = [
            (kind.call(&[]), KindRefusal::ArgumentMissing),
            (kind.call(&[("note", FactValue::number(1))]), KindRefusal::ArgumentTypeWrong),
            (kind.call(&[("note", text("a")?), ("other", text("b")?)]), KindRefusal::ArgumentUnknown),
            (kind.call(&[("note", text("a")?), ("note", text("b")?)]), KindRefusal::ArgumentUnknown),
        ];
        for (got, want) in calls {
            if got.as_ref().err() != Some(&want) {
                return Err(format!("a call: want {want:?} ({}), got {got:?}", want.code()));
            }
        }
        let text_parameter = [("a", unit::operations::ParameterType::Fact(FactType::Text))];
        let declared = [
            (operations::Operation::declared(&[("a", unit::operations::ParameterType::Fact(FactType::Text)), ("a", unit::operations::ParameterType::Fact(FactType::Text))], Operation::Start, vec![start(&[(kit.world.attribute, "a")])?], &[]), KindRefusal::ParameterRepeated),
            (operations::Operation::declared(&text_parameter, Operation::Start, vec![start(&[(kit.world.attribute, "b")])?], &[]), KindRefusal::ParameterUnknown),
            (operations::Operation::declared(&text_parameter, Operation::Start, vec![start(&[])?], &[]), KindRefusal::ParameterUnused),
            (operations::Operation::declared(&[], Operation::Start, Vec::new(), &[]), KindRefusal::ExpansionEmpty),
            (operations::Operation::declared(&[], Operation::Move, vec![start(&[])?], &[]), KindRefusal::GrantNotInExpansion),
        ];
        for (got, want) in declared {
            if got.as_ref().err() != Some(&want) {
                return Err(format!("an operation kind: want {want:?} ({}), got {got:?}", want.code()));
            }
        }
        // A step is now made only by `Bound::start`, `join`, `path`, `state`, `retract` and `leave`, the six primitives: an operation of the wall
        // (`Declare`) has no constructor, so `KindRefusal::StepNotAPrimitive` has no caller left (listed in the hand-back).
        Ok(())
    })
}

#[test]
fn correct_transaction_is_applied_whole_or_refused_whole_and_the_writer_leaves_no_part_of_a_refused_one() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let kind = Transaction::allowing(&[Effect::Value, Effect::Fact], &[]).map_err(shown)?;
        let (value, fact) = (Part::admitted(Effect::Value), Part::admitted(Effect::Fact));
        let torn = Part::refused(Effect::Fact, KindRefusal::AttributeNotInKind);
        let cases = [
            (kind.decide("moves value and states a fact", &[value.clone(),fact]), Ok(())),
            (kind.decide("moves value and states a fact", &[value.clone(),torn]), Err(KindRefusal::AttributeNotInKind)),
            (kind.decide("", &[value]), Err(KindRefusal::Transaction(transaction::refusal::Refusal::ReasonBlank))),
            (kind.decide("no part", &[]), Err(KindRefusal::TransactionEmpty)),
            (kind.decide("joins a node", &[Part::admitted(Effect::Membership)]), Err(KindRefusal::EffectNotAllowed)),
        ];
        for (got, want) in cases {
            if got != want {
                return Err(format!("a transaction of the kind: want {want:?}, got {got:?}"));
            }
        }
        if Transaction::allowing(&[], &[]).err() != Some(KindRefusal::EffectsNone) {
            return Err(String::from("a kind that allows no effect was admitted"));
        }
        // The writer holds the same wholeness: one act of two paths, the second refused (the unit may not owe), no path applied.
        // A path and a fact in one act is refused by the writer, NodeRefusal::OperationNotOne: an act calls one primitive.
        let data = kit.data().await?;
        let starting = data.world.valued_starting(World::sides(false, true))?;
        let unit = starting.unit();
        ok(data.writer.apply(data.world.starts(&starting)?).await, "a unit started")?;
        let treasury = data.world.treasury()?;
        let whole = data.world.command("two paths, both admitted", vec![data.world.path(5, treasury, unit)?, data.world.path(3, unit, treasury)?])?;
        ok(data.writer.apply(whole).await, "a transaction whose every part is admitted is applied whole")?;
        let before = image(&kit.lane.walls, &data.writer).await?;
        let torn_act = data.world.command("two paths, the second leaves the unit owing", vec![data.world.path(5, treasury, unit)?, data.world.path(9, unit, treasury)?])?;
        denied(data.writer.apply(torn_act).await, Cause::Record(RecordRefusal::HoldingBelowZero), "a transaction with one refused part")?;
        let after = image(&kit.lane.walls, &data.writer).await?;
        if before.holdings == after.holdings && before.facts == after.facts && before.paths == after.paths && before.versions == after.versions {
            Ok(())
        } else {
            Err(String::from("a refused transaction left a path, a holding, a fact or a version of one of its parts"))
        }
    })
}
