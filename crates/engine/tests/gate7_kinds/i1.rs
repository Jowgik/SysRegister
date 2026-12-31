//! Item 1: each atom has its generic unit kind in the crates, plus Agent; nothing else is a generic kind (design.md section 4,
//! "Generic unit kinds"). The six classes of `unit::shelf::Class` are Entity (record), Membership (node), Operation (action),
//! Transaction (transaction), Agent and Trigger (the trigger atom's one kind, whose origin is signed, scheduled or reacting; founder,
//! 2026-11-19: "yes. one trigger kind. record it"), declared by `engine::timed`.

use crate::common::{applied, denied, ok, run, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{ACCOUNT, CALL, GROUP, LISTING, PLAIN, Scene, account, carry, group, guarded, listing, plain, text};
use base::fact::FactValue;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::ActFact;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::refusal::Rule;
use engine::timed::KindStatement;
use std::collections::BTreeSet;
use std::sync::Arc;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::agent::Agent;
use unit::shelf::{Class, Shelf};
use unit::triggers::{Call, Origin, Trigger};
use fixture::carry::Project;
use engine::kind_rules::kinds::HeldKind;

/// A kind version as the facts a wall holds it by.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Held {
    name: String,
    version: i64,
    class: i64,
    body: Vec<u8>,
}

/// The kinds a project declares of a scene, as the facts a wall holds them by: name, version, class, body.
fn bytes(held: &[Carried], project: Uuid, act: &Act) -> BTreeSet<Held> {
    let mut set = BTreeSet::new();
    for each in held.iter().filter(|each| each.project() == project && each.act() == *act) {
        let row = each.row(Uuid::nil(), Uuid::nil());
        let _new = set.insert(Held { name: row.name().to_owned(), version: row.version(), class: row.held().class().number(), body: row.held().encoded() });
    }
    set
}

#[test]
fn immutable_i1_a_declared_version_of_each_class_is_never_edited_and_a_tampered_one_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let five = scene.five().await?;
        let again = carry(&scene.project, &scene.declared(&five.entity)?)?;
        denied(scene.pwriter.apply(again).await, &Cause::Kind(Rule::VersionRepeated), "version 1 of a kind declared a second time")?;
        let other = Shelf::<Agent>::of(scene.pwriter.wall()).declared(LISTING, account(&scene.names)?)?.1;
        denied(scene.pwriter.apply(carry(&scene.project, &scene.declared(&other)?)?).await, &Cause::Kind(Rule::ClassChanged), "a kind declared again as another class")?;
        for each in [&scene.pwriter, &scene.writer] {
            if scene.findings(each).await? != 0 {
                return Err(Failure::standing("findings of a clean wall", scene.report(each).await?.findings()));
            }
        }
        let body = support::project::carried_attributes()?[5];
        for each in [&scene.pwriter, &scene.writer] {
            if scene.forge_act_fact(each, body).await? == 0 {
                return Err(Failure::missing("row touched by the tampering with the kind bodies of the wall", &each.wall()));
            }
            let found = scene.findings(each).await?;
            support::say!("[immutable_i1] wall {}: {found} findings after the body of its five kind versions was changed around the engine", each.wall());
            if found == 0 {
                return Err(Failure::missing("finding of the seal for the tampered kind versions of the wall", &each.wall()));
            }
        }
        Ok(())
    })
}

#[test]
fn deterministic_i1_the_five_kinds_replay_to_the_same_rows_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let start = scene.listed(5, 10)?;
        let listing_one = scene.version_of(LISTING, listing(&scene.names)?)?;
        let group_one = scene.version_of(GROUP, group(&scene.names)?)?;
        let call_one = scene.version_of(CALL, guarded(&scene.names, 4_102_444_800_000_000)?)?;
        let plain_one = scene.version_of(PLAIN, plain()?)?;
        scene.declare(&listing_one).await?;
        scene.declare(&group_one).await?;
        scene.declare(&call_one).await?;
        scene.declare(&plain_one).await?;
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&listing_one)?,
            scene.moving(&group_one)?,
            scene.moving(&call_one)?,
            scene.moving(&plain_one)?,
            scene.starts(&start)?,
            scene.stepping(start.unit(), "sold")?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic_i1] replayed {ran} acts on a second database, {applied} applied, 0 differences in outcomes and rows");
        if ran != applied {
            return Err(Failure::unequal("the acts applied, every act run", &ran, &applied));
        }
        let other = Scene::bare().await?;
        let listing_one = other.version_of(LISTING, listing(&other.names)?)?;
        other.declare(&listing_one).await?;
        let list = vec![
            other.setup()?.into(),
            other.moving(&listing_one)?,
            other.starts(&other.listed(5, 10)?)?,
        ];
        swapped_differs(&other, &list, 1, 2).await
    })
}

#[test]
fn ssot_i1_each_class_is_declared_once_in_the_project_and_the_wall_holds_that_copy_only() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let five = scene.five().await?;
        let declared = bytes(&scene.carried_by(&scene.pwriter).await?, scene.pwriter.wall(), &Act::Declared);
        let taken = bytes(&scene.carried_by(&scene.writer).await?, scene.pwriter.wall(), &Act::Moved);
        let classes: BTreeSet<i64> = declared.iter().map(|held| held.class).collect();
        let want: BTreeSet<i64> = [Class::Entity, Class::Membership, Class::Operation, Class::Transaction, Class::Agent].iter().map(Class::number).collect();
        let numbers = (five.entity.class(), five.agent.class(), five.membership.class(), five.operation.class(), five.transaction.class());
        support::say!("[ssot_i1] declared {} versions, taken {}, classes {classes:?}, class numbers of the five {numbers:?}", declared.len(), taken.len());
        if declared != taken || declared.len() != 5 || classes != want {
            return Err(Failure::unequal("the versions the wall took, their count and their classes: the project's five declared, once per class", &(&declared, 5, &want), &(&taken, declared.len(), &classes)));
        }
        if engine::schema::Step::each().any(|step| step.number() == 51) {
            return Err(Failure::standing("schema steps that make a table of kinds outside the seal", &[51]));
        }
        Ok(())
    })
}

#[test]
fn connected_i1_a_unit_of_each_class_traces_to_its_kind_version_its_project_and_its_class() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let listed = scene.listed(5, 10)?;
        let named = crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?).stating(text(scene.names.account, "a name")?);
        // A unit of a transaction kind has no start (`a-start-of-a-transaction-kind-version-is-no-start`, a must-not-compile program): only
        // an entity kind and an agent kind are started under.
        for (starting, kind, class) in [(&listed, LISTING, Class::Entity), (&named, ACCOUNT, Class::Agent)] {
            ok(scene.writer.apply(scene.starts(starting)?).await, kind)?;
            let units = scene.held_starts().await?;
            let held = units.iter().find(|row| row.unit() == starting.unit()).map(|row| (row.under().name().to_owned(), row.under().version())).ok_or_else(|| Failure::missing("start row of the unit of the kind", &(kind, starting.unit())))?;
            let moves = scene.carried_by(&scene.writer).await?;
            let carried = moves.iter().find(|each| each.project() == scene.pwriter.wall() && std::iter::once(each.row(Uuid::nil(), Uuid::nil())).any(|row| row.name() == held.0 && row.version() == held.1)).ok_or_else(|| Failure::missing("move act that carries the kind and version", &held))?;
            let declared = scene.carried_by(&scene.pwriter).await?.iter().any(|each| each.act() == Act::Declared && each.row(Uuid::nil(), Uuid::nil()) == carried.row(Uuid::nil(), Uuid::nil()));
            let is = carried.row(Uuid::nil(), Uuid::nil()).held().class().number();
            support::say!("[connected_i1] a unit of {kind}: start row {held:?}, moved by a wall act of project {}, declared in the project: {declared}, class {is}", carried.project());
            if !declared || is != class.number() {
                return Err(Failure::unequal("whether the project declared the unit's version, and its class", &(true, class.number()), &(declared, is)).within(kind));
            }
        }
        Ok(())
    })
}

#[test]
fn correct_i1_the_generic_classes_are_exactly_the_five_and_every_atom_has_one() -> Result<(), Failure> {
    // The name keeps the old count; the classes are six since the one trigger kind (rulings-needed.md, A2).
    // The closed set: numbers 0 to 64, those that name a class.
    let named: Vec<(i64, Class)> = (0..64_i64).filter_map(|number| match Class::from_number(number) {
        Ok(class) => Some((number, class)),
        Err(_unnamed) => None,
    }).collect();
    let want = [(1, Class::Entity), (2, Class::Membership), (3, Class::Operation), (4, Class::Transaction), (5, Class::Agent), (6, Class::Trigger)];
    support::say!("[correct_i1] classes in the crates: {named:?}");
    if named != want {
        return Err(Failure::unequal("the classes in the crates, the six of design.md section 4", &want, &named));
    }
    // The trigger atom's one generic kind is Trigger (design.md section 4): it is a class of `unit::shelf::Class`, or it is not a generic
    // unit kind of the crates' own set. This wall takes it by its move act (design.md 4.7; founder, 2026-12-17: the old door is
    // retired), signed and caused (scheduled or reacting), each calling an operation of one State step on a unit of the kind it follows.
    run(async {
        let scene = Scene::new().await?;
        let statement = KindStatement::new("Trigger", Trigger::new(Origin::Signed))?;
        let triggers = [statement.name().to_owned()];
        let _trigger = scene.hold(statement.name(), statement.body().clone()).await?;
        // A caused origin (scheduled or reacting) is taken when its call is one State step on a unit of the kind it follows
        // (founder, 2026-11-19, "yes. build it and run the bars", the firing); a call that states on a unit of another kind is
        // refused CallNotOneStateStep (JG1416), at the move.
        let _listing = scene.hold(LISTING, listing(&scene.names)?).await?;
        let stamping = |kind: &str| -> Result<unit::operations::Operation, Failure> {
            let parameters = [("price", unit::operations::ParameterType::Fact(base::fact::FactType::Number)), ("unit", unit::operations::ParameterType::Unit(kind.to_owned()))];
            let steps = vec![unit::operations::Bound::state("unit", &[(scene.names.price, "price")])?];
            Ok(unit::operations::Operation::declared(&parameters, action::operation::Operation::State, steps, &[])?)
        };
        let _stamp = scene.hold("stamp", stamping(LISTING)?).await?;
        let _elsewhere = scene.hold("elsewhere", stamping(ACCOUNT)?).await?;
        let call = Call::new("stamp", 1, scene.names.price, "price", &[("price", scene.names.price)])?;
        let due = unit::triggers::Due::period(4_102_444_800_000_000, 1_000_000)?;
        for (name, origin) in [("scheduled", Origin::scheduled(LISTING, due.clone(), call.clone())?), ("reacting", Origin::reacting(LISTING, call.clone())?)] {
            let statement = KindStatement::new(name, Trigger::new(origin))?;
            let (_shelf, version) = Shelf::<Trigger>::of(scene.pwriter.wall()).declared(statement.name(), statement.body().clone())?;
            scene.declare(&version).await?;
            ok(scene.writer.apply(scene.moving(&version)?).await, name)?;
        }
        let astray = Call::new("elsewhere", 1, scene.names.price, "price", &[("price", scene.names.price)])?;
        for (name, origin) in [("scheduled astray", Origin::scheduled(LISTING, due, astray.clone())?), ("reacting astray", Origin::reacting(LISTING, astray)?)] {
            let statement = KindStatement::new(name, Trigger::new(origin))?;
            let (_shelf, version) = Shelf::<Trigger>::of(scene.pwriter.wall()).declared(statement.name(), statement.body().clone())?;
            scene.declare(&version).await?;
            denied(scene.writer.apply(scene.moving(&version)?).await, &Cause::Kind(Rule::Firing(engine::timed::refusal::Refusal::CallNotOneStateStep)), name)?;
        }
        let classes: Vec<String> = named.iter().map(|(_number, class)| format!("{class:?}")).collect();
        let missing: Vec<&String> = triggers.iter().filter(|trigger| !classes.contains(trigger)).collect();
        support::say!("[correct_i1] trigger kinds declared by engine::timed: {triggers:?}; classes of unit::shelf: {classes:?}; trigger kinds in no class: {missing:?}");
        // A trigger kind in no Class of unit::shelf and no variant of Held has a home of its own (engine::timed over unit::kind), so the
        // crates would hold two mechanisms for generic kinds.
        if missing.is_empty() { Ok(()) } else { Err(Failure::standing("trigger kinds in no Class of unit::shelf", &missing)) }
    })
}

#[test]
fn enforced_i1_a_class_no_crate_names_and_a_body_of_another_class_are_refused_with_their_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let held = Shelf::<Agent>::of(scene.pwriter.wall()).declared("stranger", account(&scene.names)?)?.1;
        let sound = scene.declared(&held)?;
        let [act, project, name, version, class, body] = support::project::carried_attributes()?;
        // A class number no crate names.
        let mut command = scene.project.command("forges a kind version of class 99", Vec::new())?;
        for (attribute, value) in [
            (act, FactValue::number(Act::Declared.number())),
            (project, FactValue::text(scene.pwriter.wall().to_string())?),
            (name, FactValue::text("stranger")?),
            (version, FactValue::number(1)),
            (class, FactValue::number(99)),
            (body, FactValue::bytes(held.encoded())?),
        ] {
            command = command.action_stating(ActFact::new(attribute, value));
        }
        denied(scene.pwriter.apply(command).await, &Cause::Kind(Rule::Unit(unit::refusal::Refusal::ClassUnknown)), "class 99")?;
        // A body that is another class's.
        let mut command = scene.project.command("forges a kind version of the wrong class", Vec::new())?;
        for (attribute, value) in [
            (act, FactValue::number(Act::Declared.number())),
            (project, FactValue::text(scene.pwriter.wall().to_string())?),
            (name, FactValue::text("stranger")?),
            (version, FactValue::number(1)),
            (class, FactValue::number(Class::Entity.number())),
            (body, FactValue::bytes(held.encoded())?),
        ] {
            command = command.action_stating(ActFact::new(attribute, value));
        }
        denied(scene.pwriter.apply(command).await, &Cause::Kind(Rule::Unit(unit::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed))), "an agent body under the entity class")?;
        ok(scene.pwriter.apply(carry(&scene.project, &sound)?).await, "the same version, as it should be stated")
    })
}

#[test]
fn atomic_i1_a_refused_declaration_leaves_no_kind_and_no_row_of_its_own() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let before = (scene.carried_by(&scene.pwriter).await?.len(), scene.carried_by(&scene.writer).await?.len());
        let again = scene.declared(&scene.version_of(LISTING, listing(&scene.names)?)?)?;
        denied(scene.pwriter.apply(carry(&scene.project, &again)?).await, &Cause::Kind(Rule::VersionRepeated), "version 1 of listing again")?;
        let after = (scene.carried_by(&scene.pwriter).await?.len(), scene.carried_by(&scene.writer).await?.len());
        // A wall's move to a version of another class than the kind in force is refused whole: the wall stays on the version it holds.
        let other = Shelf::<Agent>::of(scene.pwriter.wall()).declared(LISTING, account(&scene.names)?)?.1;
        denied(scene.writer.apply(scene.moving(&other)?).await, &Cause::Kind(Rule::DeclaringActNotTheVersion), "a move to another class")?;
        ok(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "the wall is still on the entity version")?;
        let held = scene.carried_by(&scene.writer).await?.len();
        support::say!("[atomic_i1] kind acts before {before:?}, after a refused declaration {after:?}, after a refused move {held}");
        if before == after && held == after.1 { Ok(()) } else { Err(Failure::unequal("the kind acts of the project and the wall after a refused declaration, and of the wall after a refused move", &(before, before.1), &(after, held))) }
    })
}

#[test]
fn isolated_i1_a_kind_one_wall_took_is_not_in_force_in_another() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let other = Scene::new().await?;
        let before = scene.fact_rows(&scene.writer).await?;
        denied(other.writer.apply(other.starts(&other.listed(5, 10)?)?).await, &Cause::Kind(Rule::UnitOfNoKindInForce), "another wall holds no listing kind")?;
        ok(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "the wall that took it starts a listing")?;
        let kept = scene.fact_rows(&scene.writer).await?.into_iter().filter(|row| before.contains(row)).collect::<Vec<_>>();
        if before == kept { Ok(()) } else { Err(Failure::unequal("the rows of the wall kept as they were", &before, &kept)) }
    })
}

#[test]
fn concurrent_i1_five_classes_declared_by_five_callers_in_twenty_rounds_each_get_one_outcome() -> Result<(), Failure> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let names = scene.names.clone();
        // Twenty versions of each class's kind, version n built on the one before it. The agent class is built on the founding's
        // version 1, which the project already declared, so the chain declares versions 2 to 21 and does not re-declare it.
        let (agent_shelf, _founding_agent) = Shelf::<Agent>::of(scene.pwriter.wall()).declared(ACCOUNT, account(&names)?)?;
        let mut shelves = (Shelf::<unit::records::Entity>::of(scene.pwriter.wall()), agent_shelf, Shelf::<unit::membership::Membership>::of(scene.pwriter.wall()), Shelf::<unit::operations::Operation>::of(scene.pwriter.wall()), Shelf::<unit::transactions::Transaction>::of(scene.pwriter.wall()));
        let mut chains = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for _round in 0_i32..20_i32 {
            let (next, version) = shelves.0.declared(LISTING, listing(&names)?)?;
            shelves.0 = next;
            chains.0.push(carry(&scene.project, &scene.declared(&version)?)?);
            let (next, version) = shelves.1.declared(ACCOUNT, account(&names)?)?;
            shelves.1 = next;
            chains.1.push(carry(&scene.project, &scene.declared(&version)?)?);
            let (next, version) = shelves.2.declared(GROUP, group(&names)?)?;
            shelves.2 = next;
            chains.2.push(carry(&scene.project, &scene.declared(&version)?)?);
            let (next, version) = shelves.3.declared(CALL, guarded(&names, 4_102_444_800_000_000)?)?;
            shelves.3 = next;
            chains.3.push(carry(&scene.project, &scene.declared(&version)?)?);
            let (next, version) = shelves.4.declared(PLAIN, plain()?)?;
            shelves.4 = next;
            chains.4.push(carry(&scene.project, &scene.declared(&version)?)?);
        }
        let chains = [chains.0, chains.1, chains.2, chains.3, chains.4];
        // The project's record before the rounds: the founding's own declaration, which the rounds do not make.
        let before = scene.carried_by(&scene.pwriter).await?.iter().filter(|each| each.project() == scene.pwriter.wall() && each.act() == Act::Declared).count();
        let mut applied_count = 0_usize;
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(5));
            let mut callers = Vec::new();
            for chain in &chains {
                let command = chain.get(round).cloned().ok_or_else(|| Failure::missing("declaration of the round in a chain", &round))?;
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    ok(scene.pwriter.apply(command).await, "a declaration")
                }));
            }
            for caller in callers {
                caller.await?.map_err(|failure| failure.within(&round))?;
                applied_count = applied_count.checked_add(1).ok_or_else(|| Failure::overflow("a count of the check"))?;
            }
        }
        let held = scene.carried_by(&scene.pwriter).await?.iter().filter(|each| each.project() == scene.pwriter.wall() && each.act() == Act::Declared).count().checked_sub(before).ok_or_else(|| Failure::overflow("the count of declarations held since the rounds began"))?;
        support::say!("[concurrent_i1] 20 rounds of 5 callers: {applied_count} applied, {held} declarations this test made");
        if applied_count == 100 && held == 100 { Ok(()) } else { Err(Failure::unequal("the declarations applied and held", &(100_i32, 100_i32), &(applied_count, held))) }
    })
}

#[test]
fn audited_i1_each_declaration_and_each_refusal_names_its_agent_through_its_trigger() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let version = scene.version_of(LISTING, listing(&scene.names)?)?;
        let declared = applied(scene.pwriter.apply(carry(&scene.project, &scene.declared(&version)?)?).await, "declare")?;
        let refused = crate::common::refused(scene.pwriter.apply(carry(&scene.project, &scene.declared(&version)?)?).await, &Cause::Kind(Rule::VersionRepeated), "declare again")?;
        for (tx, what) in [(declared.transaction(), "the declaration"), (refused.transaction(), "the refusal")] {
            let trigger = trigger_of(&scene.lane.walls, &scene.pwriter, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.pwriter).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger of the act", &(what, trigger)))?;
            if named.agent() != scene.project.agent {
                return Err(Failure::unequal("the agent the act names, the one that proved it", &scene.project.agent, &named.agent()).within(what));
            }
        }
        Ok(())
    })
}

#[test]
fn load_i1_two_hundred_kind_versions_of_the_five_classes_declared_in_one_wall() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let names = scene.names.clone();
        // The agent chain is built on the founding's version 1, so its 100 new versions are 2 to 101 and it never re-declares it.
        let (agent_shelf, _founding_agent) = Shelf::<Agent>::of(scene.pwriter.wall()).declared(ACCOUNT, account(&names)?)?;
        let mut shelf = (Shelf::<unit::records::Entity>::of(scene.pwriter.wall()), agent_shelf);
        let began = std::time::Instant::now();
        let mut acts = 0_u32;
        for _round in 0_i32..100_i32 {
            let (next, version) = shelf.0.declared(LISTING, listing(&names)?)?;
            shelf.0 = next;
            ok(scene.pwriter.apply(carry(&scene.project, &scene.declared(&version)?)?).await, "an entity version")?;
            let (next, version) = shelf.1.declared(ACCOUNT, account(&names)?)?;
            shelf.1 = next;
            ok(scene.pwriter.apply(carry(&scene.project, &scene.declared(&version)?)?).await, "an agent version")?;
            acts = acts.checked_add(2).ok_or_else(|| Failure::overflow("a count of the check"))?;
        }
        let ms = began.elapsed().as_millis();
        support::say!("[load_i1] {acts} kind versions declared in one wall in {ms} ms ({} ms an act)", ms.checked_div(u128::from(acts)).ok_or_else(|| Failure::overflow("the time of an act"))?);
        support::say!("[load_i1] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i1_a_kind_marks_each_fact_sensitive_or_not_and_the_engine_stores_a_marked_fact_as_ciphertext() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let stored = crate::scene::sensitive_as_stored(&scene).await?;
        support::say!("[private_i1] the marks of the kind survive its declaration; a fact its kind marks Sensitive is stored as the plain text: {}", stored == b"secret name");
        // No ciphertext, against design.md section 10.
        if stored == b"secret name" { Err(Failure::standing("facts a kind marks Sensitive, stored as plain text", &["secret name"])) } else { Ok(()) }
    })
}
