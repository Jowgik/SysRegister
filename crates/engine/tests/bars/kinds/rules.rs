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
use crate::common::{Failure, Mounting as _, World, applied, denied, image, ok, rows, run};
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, FactAsk, Starting};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::kinds::Failure as KindFailure;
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

fn text(stated: &str) -> Result<FactValue, Failure> {
    Ok(FactValue::text(stated)?)
}

/// What a kind made of an act's facts, its failure the refusal of the unit that refused.
fn made<T>(got: Result<T, KindFailure>) -> Result<T, Failure> {
    got.map_err(|failure| match failure {
        KindFailure::Kind(refusal) => Failure::from(refusal),
        KindFailure::Unit(refusal) => Failure::from(refusal),
        KindFailure::Record(refusal) => Failure::from(refusal),
    })
}

fn kind_is(got: Result<Starting, KindFailure>, want: &KindRefusal, what: &str) -> Result<(), Failure> {
    match got {
        Err(KindFailure::Kind(refusal)) if refusal == *want => Ok(()),
        other => Err(Failure::unrefused(want, &other).within(what)),
    }
}

fn entity(kit: &Kit) -> Result<Entity, Failure> {
    Ok(Entity::new(kit.world.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(kit.note, Sensitivity::NotSensitive)?.then("open", "closed")?)
}

/// The wall's kinds holding `version`, built as the wall holds a declaration, so the judge reads the kind from an act's plan.
fn wall_kinds(wall: Uuid, version: &Version<Entity>) -> Result<WallKinds, Failure> {
    let held = Held::stored(<Entity as Body>::CLASS.number(), version.name(), version.version(), &version.encoded())?;
    Ok(WallKinds::of(wall).declared(&Declaration::of(wall, base::id::issue(), held))?)
}

/// The data wall holds `version`: the project declares it, and the wall moves to it carrying the project's sealed act.
async fn holds<B: Body>(kit: &Kit, data: &Data, version: &Version<B>) -> Result<(), Failure> {
    kit.defined(version, &declarations_with_note(&kit.world, kit.note)?, "declares the kind").await?;
    data.moves(kit, version, &declarations_with_note(&data.world, kit.note)?, "moves to the kind").await
}

/// The fact record kind of the kit, declared by an act, and the version the data wall holds.
async fn entity_in_force(kit: &Kit, data: &Data) -> Result<Version<Entity>, Failure> {
    let (_shelf, version) = Shelf::<Entity>::of(kit.writer.wall()).declared("kind alpha", entity(kit)?)?;
    holds(kit, data, &version).await?;
    Ok(version)
}

fn facts(kit: &Kit, state: &str) -> Result<BTreeMap<Uuid, FactValue>, Failure> {
    Ok(BTreeMap::from([(kit.world.attribute, text(state)?), (kit.note, text("a note")?)]))
}

/// The name and version a unit's start row holds its kind by.
async fn pinned(kit: &Kit, data: &Data, unit: Uuid) -> Result<(String, i64), Failure> {
    let all: Vec<record::start::Start<Read>> = rows(&kit.lane.walls, &data.writer, store::record::start::StartColumn::Table).await?;
    let start = all.iter().find(|row| row.unit() == unit).ok_or_else(|| Failure::missing("start row of the unit", &unit))?;
    Ok((start.under().name().to_owned(), start.under().version()))
}

#[test]
fn correct_entity_a_start_and_a_step_are_judged_by_the_kind_then_applied_by_the_writer() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let version = entity_in_force(&kit, &data).await?;
        let good = made(Starting::of_entity(&version, &facts(&kit, "open")?))?;
        let unit = good.unit();
        ok(data.writer.apply(data.world.starts(&good)?).await, "a unit that starts in the kind's first state")?;
        let at = pinned(&kit, &data, unit).await?;
        if at != (String::from("kind alpha"), 1) {
            return Err(Failure::unequal("the kind and the version the unit is pinned to", &("kind alpha", 1), &at));
        }
        kind_is(Starting::of_entity(&version, &facts(&kit, "closed")?), &KindRefusal::StartStateWrong, "a start in a state that is not the first")?;
        kind_is(Starting::of_entity(&version, &BTreeMap::from([(kit.note, text("only a note")?)])), &KindRefusal::StateMissing, "a start with no state fact")?;
        kind_is(
            Starting::of_entity(&version, &BTreeMap::from([(kit.world.attribute, text("open")?), (attribute::issue(), text("x")?)])),
            &KindRefusal::AttributeNotInKind,
            "a fact of an attribute the kind does not describe",
        )?;
        let step = made(Changing::of_step(&version, unit, "open", "closed"))?;
        ok(data.writer.apply(data.world.command("closes the unit", Vec::new())?.changing(step)).await, "a step the kind names")?;
        match (Changing::of_step(&version, unit, "closed", "open"), Changing::of_step(&version, unit, "open", "open")) {
            (Err(KindFailure::Kind(KindRefusal::TransitionRefused)), Err(KindFailure::Kind(KindRefusal::TransitionRefused))) => {}
            other => return Err(Failure::unrefused(&KindRefusal::TransitionRefused, &other).within("two steps the kind does not name")),
        }
        // The wall's own declarations are the second line: a fact the kind never saw is refused by the writer.
        let undeclared = Changing::new(unit).stating(FactAsk::new(attribute::issue(), text("x")?, Stance::Assert));
        denied(
            data.writer.apply(data.world.command("states a fact of no declaration", Vec::new())?.changing(undeclared)).await,
            &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
            "the writer refuses a fact of an attribute the wall never declared, kind or no kind",
        )
    })
}

#[test]
fn correct_entity_with_measures_balances_every_act_declares_its_sides_and_refuses_value_without_them_jg1236() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let sides = Sides::declare(Permit::Allowed, Permit::Refused);
        let valued = entity(&kit)?.valued(sides).measuring(kit.world.measure)?;
        let (_shelf, version) = Shelf::<Entity>::of(kit.writer.wall()).declared("kind beta", valued)?;
        let data = kit.data().await?;
        holds(&kit, &data, &version).await?;
        // An entity declares its measures and sides without losing a property of its facts and state: every refusal stays.
        kind_is(Starting::of_entity(&version, &facts(&kit, "closed")?), &KindRefusal::StartStateWrong, "the first state, held by an entity with measures")?;
        kind_is(Starting::of_entity(&version, &BTreeMap::from([(kit.note, text("n")?)])), &KindRefusal::StateMissing, "the state fact, held by an entity with measures")?;
        let good = made(Starting::of_entity(&version, &facts(&kit, "open")?))?;
        let unit = good.unit();
        ok(data.writer.apply(data.world.starts(&good)?).await, "a value unit started under the kind")?;
        // Value: every act's legs sum to zero in the kind's measures, judged by the wall's kinds from the act's plan.
        let wall = kit.writer.wall();
        let one = base::id::issue();
        let declared = wall_kinds(wall, &version)?;
        let pin = Under::of(version.name(), version.version())?;
        declared
            .judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, kit.world.measure, -5).leg(one, kit.world.measure, 5))
            .map_err(|cause| Failure::from(cause).within("balanced legs"))?;
        // No measures declared: every value move is refused with its own code, beside the entity that declares them.
        let undeclared = entity(&kit)?;
        let (_unvalued_shelf, unvalued) = Shelf::<Entity>::of(wall).declared("kind unvalued", undeclared.clone())?;
        let unvalued_kinds = wall_kinds(wall, &unvalued)?;
        let unvalued_pin = Under::of(unvalued.name(), unvalued.version())?;
        match (
            unvalued_kinds.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, unvalued_pin.clone()).leg(one, kit.world.measure, -5)),
            unvalued_kinds.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, unvalued_pin.clone())),
            undeclared.clone().measuring(kit.world.measure),
        ) {
            (Err(Cause::Kind(Rule::Unit(KindRefusal::ValueNotDeclared))), Ok(()), Err(KindRefusal::ValueNotDeclared)) => {}
            other => return Err(Failure::unrefused(&KindRefusal::ValueNotDeclared, &other).within("a value move of an entity declaring no measures, beside an act that moves none")),
        }
        let elsewhere = attribute::issue();
        match (
            declared.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, kit.world.measure, 5)),
            declared.judge(&ActPlan::acted(Acting::of("", &[]), 0).unit(one, pin.clone()).leg(one, elsewhere, 5)),
        ) {
            (Err(Cause::Kind(Rule::LegsNotBalanced)), Err(Cause::Kind(Rule::Unit(KindRefusal::MeasureNotInKind)))) => {}
            other => return Err(Failure::unequal("legs that do not balance, and a leg outside the kind's measures", &(Rule::LegsNotBalanced, KindRefusal::MeasureNotInKind), &other)),
        }
        // The sides the kind declares are the unit's: it may owe and may not hold, and the writer holds it to them.
        let treasury = data.world.treasury()?;
        denied(
            data.writer.apply(data.world.command("gives the unit value", vec![data.world.path(5, treasury, unit)?])?).await,
            &Cause::Record(RecordRefusal::HoldingAboveZero),
            "a unit of a kind that may not hold",
        )?;
        ok(data.writer.apply(data.world.command("the unit owes", vec![data.world.path(5, unit, treasury)?])?).await, "a unit of a kind that may owe")?;
        let holdings = image(&kit.lane.walls, &data.writer).await?.holdings;
        if holdings.iter().any(|row| row.contains(&unit.to_string())) { Ok(()) } else { Err(Failure::unequal("the holding rows, one of the unit's debt among them", &unit, &holdings)) }
    })
}

/// The seven lines of the Fano plane over seven points: seven members, seven nodes, three of each way.
const FANO: [[usize; 3]; 7] = [[0, 1, 2], [0, 3, 4], [0, 5, 6], [1, 3, 5], [1, 4, 6], [2, 3, 6], [2, 4, 5]];

fn at(units: &[Starting], index: usize) -> Result<&Starting, Failure> {
    units.get(index).ok_or_else(|| Failure::missing("unit at the place", &index))
}

/// The held members of each node as the kind's judge takes them: each node `open`, each member in the state `member`.
fn judged(held: &BTreeMap<Uuid, BTreeSet<Uuid>>) -> BTreeMap<Uuid, Node> {
    held.iter().map(|(node, members)| (*node, members.iter().fold(Node::in_state("open"), |node, member| node.with(*member, "account", "member")))).collect()
}

async fn held_by(kit: &Kit, data: &Data, nodes: &[Uuid]) -> Result<BTreeMap<Uuid, BTreeSet<Uuid>>, Failure> {
    let changes: Vec<Change<Read>> = rows(&kit.lane.walls, &data.writer, MembershipColumn::Table).await?;
    let roster = Roster::from_latest(data.writer.wall(), &changes)?;
    Ok(nodes.iter().map(|node| (*node, match roster.members(*node) { node::roster::Joined::Ever(members) => members.iter().map(node::member::Member::id).collect(), node::roster::Joined::Never => BTreeSet::new() })).collect())
}

async fn started(data: &Data, how_many: usize) -> Result<Vec<Starting>, Failure> {
    let mut units = Vec::new();
    for _unit in 0..how_many {
        let starting = data.world.valued_starting(World::sides(true, true))?;
        ok(data.writer.apply(data.world.starts(&starting)?).await, "a unit started")?;
        units.push(starting);
    }
    Ok(units)
}

#[test]
fn correct_membership_the_writers_nodes_hold_the_designs_counts_exactly_on_both_sides() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let units = started(&data, 7).await?;
        let mut nodes = Vec::new();
        for line in FANO {
            let [a, b, c] = line;
            let begins = data.world.command("a line begun", Vec::new())?;
            let node = Beginning::by(data.writer.wall(), begins.transaction(), 0, at(&units, a)?, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(at(&units, b)?).with(at(&units, c)?);
            ok(data.writer.apply(begins.beginning(node.clone())).await, "a line of three points begun")?;
            nodes.push(node.node());
        }
        let design = designed(data.world.state_attribute(), kit.note, 3, 3, Direction::Flat)?;
        let held = held_by(&kit, &data, &nodes).await?;
        design.admits(&judged(&held))?;
        // The refusals beside the good case: the writer allows a fourth point to join a line, the kind judges the counts.
        let first = nodes.first().ok_or_else(|| Failure::missing("line of three points", &nodes))?;
        let intruder = at(&units, 6)?.unit();
        let mut crowded = held.clone();
        if let Some(members) = crowded.get_mut(first) {
            let _new = members.insert(intruder);
        }
        let results = (design.admits(&judged(&crowded)), Membership::stating(base::id::issue(), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat).and_then(|stating| stating.rule("open", "member", Count::between(1, 1)?, Count::at_most(0))).and_then(Stating::declared));
        if results.0 == Err(KindRefusal::NodeSizeWrong) && results.1 == Err(KindRefusal::DesignInconsistent) {
            Ok(())
        } else {
            Err(Failure::unequal("a node of four, and a pair whose node side requires one and whose member side allows none", &(KindRefusal::NodeSizeWrong, KindRefusal::DesignInconsistent), &results))
        }
    })
}

#[test]
fn correct_membership_nesting_gives_direction_the_special_member_beside_the_inner_node() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let data = kit.data().await?;
        let units = started(&data, 3).await?;
        let (special, one, two) = (at(&units, 0)?, at(&units, 1)?, at(&units, 2)?);
        let begins_inner = data.world.command("the inner node begun", Vec::new())?;
        let inner = Beginning::by(data.writer.wall(), begins_inner.transaction(), 0, one, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(two);
        ok(data.writer.apply(begins_inner.beginning(inner.clone())).await, "the inner node")?;
        let begins_outer = data.world.command("the outer node begun", Vec::new())?;
        let outer = Beginning::by(data.writer.wall(), begins_outer.transaction(), 0, special, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(&inner);
        ok(data.writer.apply(begins_outer.beginning(outer.clone())).await, "the outer node")?;
        let held = held_by(&kit, &data, &[inner.node(), outer.node()]).await?;
        let inner_set = held.get(&inner.node()).ok_or_else(|| Failure::missing("inner node", &held))?;
        let outer_set = held.get(&outer.node()).ok_or_else(|| Failure::missing("outer node", &held))?;
        let nested = designed(kit.world.state_attribute(), kit.note, 2, 2, Direction::Nested(String::from(fixture::shared::NODE)))?;
        let flat = designed(kit.world.state_attribute(), kit.note, 2, 2, Direction::Flat)?;
        nested.directed(special.unit(), outer_set, inner.node(), inner_set)?;
        let wrong = nested.directed(one.unit(), outer_set, inner.node(), inner_set);
        let none = flat.directed(special.unit(), outer_set, inner.node(), inner_set);
        if wrong == Err(KindRefusal::NestingBroken) && none == Err(KindRefusal::NestingBroken) {
            Ok(())
        } else {
            Err(Failure::unrefused(&KindRefusal::NestingBroken, &(&wrong, &none)).within("direction by nesting: a member that is not the special one, and a flat kind"))
        }
    })
}

async fn ungranted(data: &Data) -> Result<Agent, Failure> {
    let reader = Agent::new(&data.world, "the reader")?;
    ok(data.writer.apply(data.world.starts(&reader.unit)?).await, "an agent started")?;
    ok(data.writer.apply(data.world.command("an agent's key", Vec::new())?.beginning_key(reader.key_naming(&data.world, reader.id())?.public())).await, "its key begun")?;
    Ok(reader)
}

#[test]
fn correct_operation_a_call_expands_to_its_steps_and_the_grant_it_needs_is_the_writers() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let account = crate::common::AGENT;
        let start = |facts: &[(Uuid, &str)]| Bound::start("unit", account, facts);
        let kind = operations::Operation::declared(&[("note", operations::ParameterType::Fact(FactType::Text))], Operation::Start, vec![start(&[(kit.world.attribute, "note")])?], &[])?;
        let expanded = kind.call(&[("note", text("a note")?)])?;
        let (step, argument) = match expanded.as_slice() {
            [operations::Part::Start { facts, .. }] => (Operation::Start, facts.first().map(|(_attribute, value)| value.clone()).ok_or_else(|| Failure::missing("argument of the step", "its facts"))?),
            other => return Err(Failure::unequal("the parts of the expansion, one start", &1, other)),
        };
        if step != Operation::Start || kind.grant() != Operation::Start {
            return Err(Failure::unequal("the expansion's step and the grant declared", &(Operation::Start, Operation::Start), &(step, kind.grant())));
        }
        let data = kit.data().await?;
        let starting = data.world.valued_start(World::sides(true, true))?.stating(data.world.active()?).stating(FactAsk::new(data.world.attribute, argument, Stance::Assert));
        let reader = ungranted(&data).await?;
        let got = data.writer.apply(reader.command(&data.world, "calls the operation without its grant", Vec::new())?.starting(starting.clone())).await;
        if !is_not_granted(&got) {
            return Err(Failure::unequal("an agent without the grant the operation needs", "refused NotGranted", &got));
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
                return Err(Failure::unrefused(&want, &got).within("a call"));
            }
        }
        let text_parameter = [("a", operations::ParameterType::Fact(FactType::Text))];
        let declared = [
            (operations::Operation::declared(&[("a", operations::ParameterType::Fact(FactType::Text)), ("a", operations::ParameterType::Fact(FactType::Text))], Operation::Start, vec![start(&[(kit.world.attribute, "a")])?], &[]), KindRefusal::ParameterRepeated),
            (operations::Operation::declared(&text_parameter, Operation::Start, vec![start(&[(kit.world.attribute, "b")])?], &[]), KindRefusal::ParameterUnknown),
            (operations::Operation::declared(&text_parameter, Operation::Start, vec![start(&[])?], &[]), KindRefusal::ParameterUnused),
            (operations::Operation::declared(&[], Operation::Start, Vec::new(), &[]), KindRefusal::ExpansionEmpty),
            (operations::Operation::declared(&[], Operation::Move, vec![start(&[])?], &[]), KindRefusal::GrantNotInExpansion),
        ];
        for (got, want) in declared {
            if got.as_ref().err() != Some(&want) {
                return Err(Failure::unrefused(&want, &got).within("an operation kind"));
            }
        }
        // A step is now made only by `Bound::start`, `join`, `path`, `state`, `retract` and `leave`, the six primitives: an operation of the wall
        // (`Declare`) has no constructor, so `KindRefusal::StepNotAPrimitive` has no caller left (listed in the hand-back).
        Ok(())
    })
}

#[test]
fn correct_transaction_is_applied_whole_or_refused_whole_and_the_writer_leaves_no_part_of_a_refused_one() -> Result<(), Failure> {
    run(async {
        let kit = kit().await?;
        let kind = Transaction::allowing(&[Effect::Value, Effect::Fact], &[])?;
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
                return Err(Failure::unequal("a transaction of the kind", &want, &got));
            }
        }
        let none = Transaction::allowing(&[], &[]);
        if none.as_ref().err() != Some(&KindRefusal::EffectsNone) {
            return Err(Failure::unrefused(&KindRefusal::EffectsNone, &none).within("a kind that allows no effect"));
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
        denied(data.writer.apply(torn_act).await, &Cause::Record(RecordRefusal::HoldingBelowZero), "a transaction with one refused part")?;
        let after = image(&kit.lane.walls, &data.writer).await?;
        if before.holdings == after.holdings && before.facts == after.facts && before.paths == after.paths && before.versions == after.versions {
            Ok(())
        } else {
            Err(Failure::unequal("the paths, holdings, facts and versions after a refused transaction", &before, &after))
        }
    })
}
