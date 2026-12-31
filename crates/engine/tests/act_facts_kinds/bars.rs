//! The checks, by bar (docs/design/core-rules.md). Each opens a database of its own and prints the figures it read.

use crate::common::{denied, image, ok, rows, run, Image};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{PLAIN, REGISTER, Scene, TAG, plain, registering, said, tag};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::cause::Cause;
use engine::command::Command;
use engine::declaration::fact::StatedLimits;
use engine::declaration::refusal::Refusal as Declaration;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::kinds::Held;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use transaction::Header;
use transaction::outcome::Outcome as Recorded;
use unit::records::Sensitivity;
use unit::refusal::Refusal as Unit;
use unit::shelf::{Body, Shelf, Version};
use unit::transactions::Transaction;
use fixture::carry::Project;
use engine::kind_rules::kinds::HeldKind;

/// What a fact its kind does not describe is refused with.
fn not_in_kind() -> Cause {
    Cause::Kind(Rule::Unit(Unit::AttributeNotInKind))
}

/// What a transaction named under a kind the wall does not hold in force, or a kind of another class, is refused with.
fn no_kind() -> Cause {
    Cause::Kind(Rule::UnitOfNoKindInForce)
}

/// What an attribute no wall declares is refused with (JG056).
fn undeclared() -> Cause {
    Cause::Declaration(Declaration::AttributeNotDeclared)
}

fn note(names: &crate::scene::Names) -> [(Uuid, Sensitivity); 1] {
    [(names.note, Sensitivity::NotSensitive)]
}

fn stamp(names: &crate::scene::Names) -> [(Uuid, Sensitivity); 1] {
    [(names.stamp, Sensitivity::Sensitive)]
}

/// The act that calls the register kind, states `note` of its action and `stamp` of its transaction under the plain kind.
fn both(scene: &Scene, label: &str, action: Uuid, transaction: Uuid) -> Result<Command, Failure> {
    Ok(scene.registers(label)?.action_stating(said(action, "an action fact")?).transaction_stating(said(transaction, "a transaction fact")?).transaction_under(PLAIN, 1)?)
}

/// The recorded headers of `scene`'s wall.
async fn headers(scene: &Scene) -> Result<Vec<Header<Cause, Read>>, Failure> {
    rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await
}

/// The rows gained since `was`: the carried kind versions state their bodies as action facts, so a count is read as a difference.
fn delta(now: (usize, usize), was: (usize, usize)) -> Result<(usize, usize), Failure> {
    Ok((now.0.checked_sub(was.0).ok_or_else(|| Failure::overflow("the rows gained, none lost,"))?, now.1.checked_sub(was.1).ok_or_else(|| Failure::overflow("the rows gained, none lost,"))?))
}

/// The body of a kind as its bytes.
fn tokens<B: Body>(body: &B) -> Vec<u8> {
    let mut out = Vec::new();
    body.put(&mut out);
    out
}

/// The door of a carried version against the declarations `declared` that stand for the wall: `Carried`'s own doors hold the version to them.
fn door<B: Body>(project: Uuid, version: &Version<B>, moving: Option<&Declaring>, declared: &[Uuid]) -> Result<(), Cause> {
    let any = StatedLimits::text(1, 1_048_576, engine::declaration::format::every());
    let facts: Result<Vec<_>, _> = declared.iter().map(|held| FactDeclaration::parse(&held.to_string(), &any)).collect();
    let made = match (facts, moving) {
        (Err(refusal), _) => return Err(Cause::of_declaration(refusal)),
        (Ok(facts), Some(declaring)) => Carried::moved(project, version, declaring.clone(), &facts),
        (Ok(facts), None) => Carried::declared(project, version, &facts),
    };
    made.map(|_carried| ())
}

#[test]
fn correct_a_transaction_fact_and_an_action_fact_their_kinds_describe_apply_and_are_stored_under_the_kind_named() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let (names, before) = (scene.names.clone(), scene.held_starts().await?.len());
        let (note_was, stamp_was) = (scene.facts_of(names.note).await?, scene.facts_of(names.stamp).await?);
        ok(scene.writer.apply(both(&scene, "a", names.note, names.stamp)?).await, "an action fact of the operation kind and a transaction fact of the transaction kind, each described")?;
        ok(scene.writer.apply(scene.registers("b")?.transaction_under(PLAIN, 1)?).await, "an act that states no fact under a kind that describes some")?;
        let (note, stamp) = (delta(scene.facts_of(names.note).await?, note_was)?, delta(scene.facts_of(names.stamp).await?, stamp_was)?);
        let under: Vec<String> = headers(&scene).await?.iter().filter(|header| header.under().name() == PLAIN).map(|header| format!("{}@{}", header.under().name(), header.under().version())).collect();
        let started = scene.held_starts().await?.len().checked_sub(before).ok_or_else(|| Failure::overflow("the units started, none lost,"))?;
        support::say!("[correct] note facts gained (action, transaction) {note:?}, stamp facts gained {stamp:?}, units started {started}, headers under the named kind {under:?}");
        if note == (1, 0) && stamp == (0, 1) && started == 2 && under.len() == 2 { Ok(()) } else { Err(Failure::unequal("the note facts, the stamp facts, the units started and the headers under the named kind", &((1_i32, 0_i32), (0_i32, 1_i32), 2_i32, 2_i32), &(note, stamp, started, &under))) }
    })
}

#[test]
fn correct_a_kind_that_describes_no_fact_is_the_developers_explicit_choice_and_an_act_stating_none_under_it_applies() -> Result<(), Failure> {
    run(async {
        let scene = Scene::holding(&[], &[]).await?;
        ok(scene.writer.apply(scene.registers("a")?.transaction_under(PLAIN, 1)?).await, "no fact under kinds that describe none")?;
        denied(scene.writer.apply(scene.registers("b")?.action_stating(said(scene.names.note, "n")?)).await, &not_in_kind(), "a fact under a kind that describes none: an empty set is none, never any")?;
        support::say!("[correct] a kind of no attributes admits an act of no fact and refuses a fact");
        Ok(())
    })
}

#[test]
fn enforced_a_fact_its_kind_does_not_describe_is_refused_attribute_not_in_kind_for_an_action_and_for_a_transaction() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        denied(scene.writer.apply(both(&scene, "a", names.stray, names.stamp)?).await, &not_in_kind(), "an action fact the operation kind does not describe")?;
        denied(scene.writer.apply(both(&scene, "b", names.note, names.stray)?).await, &not_in_kind(), "a transaction fact the transaction kind does not describe")?;
        denied(scene.writer.apply(both(&scene, "c", names.stamp, names.stamp)?).await, &not_in_kind(), "an action fact of an attribute only the transaction kind describes")?;
        denied(scene.writer.apply(both(&scene, "d", names.note, names.note)?).await, &not_in_kind(), "a transaction fact of an attribute only the operation kind describes")?;
        denied(scene.writer.apply(scene.starts("e")?.action_stating(said(names.note, "n")?)).await, &not_in_kind(), "an action fact of an act that calls no operation kind: the generic kind names no attribute")?;
        denied(scene.writer.apply(scene.starts("f")?.transaction_stating(said(names.stamp, "s")?)).await, &not_in_kind(), "a transaction fact of an act that names no transaction kind: the generic kind names no attribute")?;
        denied(scene.writer.apply(scene.starts("g")?.transaction_stating(said(names.stamp, "s")?).transaction_under("not held", 1)?).await, &no_kind(), "a transaction under a kind the wall does not hold")?;
        denied(scene.writer.apply(scene.starts("h")?.transaction_stating(said(names.stamp, "s")?).transaction_under(TAG, 1)?).await, &no_kind(), "a transaction under an entity kind")?;
        denied(scene.writer.apply(scene.starts("i")?.transaction_stating(said(names.stamp, "s")?).transaction_under(PLAIN, 2)?).await, &no_kind(), "a transaction under a version above the one in force")?;
        denied(scene.writer.apply(both(&scene, "j", names.note, names.ghost)?).await, &undeclared(), "a fact of an attribute the wall does not declare stays JG056, before any kind")?;
        support::say!("[enforced] ten undescribed or unresolved act facts refused with their own causes; the units started: {}", scene.held_starts().await?.len());
        Ok(())
    })
}

#[test]
fn enforced_a_kind_that_names_an_attribute_the_wall_does_not_declare_is_refused_jg056_at_the_door_of_a_carried_version() -> Result<(), Failure> {
    run(async {
    let scene = Scene::bare().await?;
    let (wall, project) = (scene.pwriter.wall(), scene.pwriter.wall());
    let names = scene.names.clone();
    let (declared, undeclared_one) = (names.stamp, names.ghost);
    let sound = scene.version_of("sound", plain(&[(declared, Sensitivity::NotSensitive)])?)?;
    scene.declare(&sound).await?;
    let sealed = scene.sealed.of(&sound)?;
    let sealed = Some(&sealed);
    let transaction = |attribute: Uuid| -> Result<Version<Transaction>, Failure> {
        let body = plain(&[(attribute, Sensitivity::NotSensitive)])?;
        Ok(Shelf::<Transaction>::of(wall).declared(PLAIN, body)?.1)
    };
    let operation = |attribute: Uuid| -> Result<Version<unit::operations::Operation>, Failure> {
        let body = registering(&names, &[(attribute, Sensitivity::NotSensitive)])?;
        Ok(Shelf::<unit::operations::Operation>::of(wall).declared(REGISTER, body)?.1)
    };
    let results = [
        door(project, &transaction(declared)?, None, &[declared]),
        door(project, &transaction(undeclared_one)?, None, &[declared]),
        door(project, &transaction(undeclared_one)?, sealed, &[declared]),
        door(project, &operation(declared)?, None, &[declared]),
        door(project, &operation(undeclared_one)?, None, &[declared]),
        door(project, &operation(undeclared_one)?, sealed, &[declared]),
    ];
    support::say!("[enforced] door results: {results:?}");
    let want = [Ok(()), Err(undeclared()), Err(undeclared()), Ok(()), Err(undeclared()), Err(undeclared())];
    if results == want { Ok(()) } else { Err(Failure::unequal("the door of a carried version", &want, &results)) }
    })
}

#[test]
fn atomic_an_act_with_a_described_action_fact_and_an_undescribed_transaction_fact_is_refused_whole_and_writes_nothing() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        let before: Image = image(&scene.lane.walls, &scene.writer).await?;
        let facts_before = scene.fact_rows(&scene.writer).await?;
        denied(scene.writer.apply(both(&scene, "a", names.note, names.stray)?).await, &not_in_kind(), "the action fact is described and the transaction fact is not")?;
        denied(scene.writer.apply(both(&scene, "b", names.stray, names.stamp)?).await, &not_in_kind(), "the transaction fact is described and the action fact is not")?;
        let after = image(&scene.lane.walls, &scene.writer).await?;
        let facts_after = scene.fact_rows(&scene.writer).await?;
        support::say!("[atomic] two refused acts left {} unit rows, {} version rows, {} unit fact rows and {} action and transaction fact rows as they were", after.units.len(), after.versions.len(), after.facts.len(), facts_after.0.len().checked_add(facts_after.1.len()).ok_or_else(|| Failure::overflow("a count"))?);
        if before.units != after.units || before.versions != after.versions || before.facts != after.facts || before.holdings != after.holdings || facts_before != facts_after {
            return Err(Failure::unequal("the units, versions, facts, holdings and act facts after a refused act", &(&before, &facts_before), &(&after, &facts_after)));
        }
        ok(scene.writer.apply(both(&scene, "c", names.note, names.stamp)?).await, "the same act with both facts described applies")
    })
}

#[test]
fn audited_a_refused_act_is_recorded_with_its_cause_under_the_kind_it_named_and_so_is_an_applied_one() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        ok(scene.writer.apply(both(&scene, "a", names.note, names.stamp)?).await, "an applied act")?;
        denied(scene.writer.apply(both(&scene, "b", names.note, names.stray)?).await, &not_in_kind(), "a refused act")?;
        let under: Vec<(String, bool, bool)> = headers(&scene)
            .await?
            .iter()
            .filter(|header| header.under().name() == PLAIN)
            .map(|header| (format!("{}@{}", header.under().name(), header.under().version()), header.outcome() == Recorded::Applied, header.outcome() == Recorded::Refused(not_in_kind())))
            .collect();
        support::say!("[audited] headers under the named kind: {under:?}");
        let applied_one = under.iter().filter(|(_name, ok, _refused)| *ok).count();
        let refused_one = under.iter().filter(|(_name, _ok, refused)| *refused).count();
        if applied_one == 1 && refused_one == 1 { Ok(()) } else { Err(Failure::unequal("the applied and the refused headers under the plain kind", &(1_i32, 1_i32), &(applied_one, refused_one, &under))) }
    })
}

#[test]
fn deterministic_the_same_acts_replay_to_the_same_outcomes_and_rows_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let names = scene.names.clone();
        let (tags, register, stamping) = (scene.version_of(TAG, tag(&names)?)?, scene.version_of(REGISTER, registering(&names, &note(&names))?)?, scene.version_of(PLAIN, plain(&stamp(&names))?)?);
        scene.declare(&tags).await?;
        scene.declare(&register).await?;
        scene.declare(&stamping).await?;
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&tags)?,
            scene.moving(&register)?,
            scene.moving(&stamping)?,
            both(&scene, "a", names.note, names.stamp)?,
            both(&scene, "b", names.note, names.stray)?,
            scene.starts("c")?.action_stating(said(names.note, "n")?),
            scene.registers("d")?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic] replayed {ran} acts, {applied} applied and {} refused, 0 differences in outcomes and rows", ran.checked_sub(applied).ok_or_else(|| Failure::overflow("the acts refused, no more applied than ran,"))?);
        if ran != 9 || applied != 7 {
            return Err(Failure::unequal("the acts applied, of those that ran, the two undescribed refused", &(7, 9), &(applied, ran)));
        }
        // The same kinds in the second database: the project's founding there declares the attributes these kinds name.
        let other = Scene::bare_named(names.clone()).await?;
        let (tags, register, stamping) = (other.version_of(TAG, tag(&names)?)?, other.version_of(REGISTER, registering(&names, &note(&names))?)?, other.version_of(PLAIN, plain(&stamp(&names))?)?);
        other.declare(&tags).await?;
        other.declare(&register).await?;
        other.declare(&stamping).await?;
        let swapped = vec![other.setup()?.into(), other.moving(&tags)?, other.moving(&register)?, other.moving(&stamping)?, both(&other, "a", other.names.note, other.names.stamp)?];
        swapped_differs(&other, &swapped, 3, 4).await?;
        let one = plain(&[(names.stamp, Sensitivity::Sensitive), (names.note, Sensitivity::NotSensitive)])?;
        let two = plain(&[(names.note, Sensitivity::NotSensitive), (names.stamp, Sensitivity::Sensitive)])?;
        let (first, second) = (tokens(&one), tokens(&two));
        support::say!("[deterministic] the body of a kind is the same whatever order its attributes were stated in: {}", first == second);
        if first == second { Ok(()) } else { Err(Failure::unequal("the body of a kind, whatever order its attributes were stated in", &first, &second)) }
    })
}

#[test]
fn isolated_a_wall_holding_a_kind_that_describes_the_fact_applies_the_act_another_wall_refuses_and_the_refusal_changes_nothing_in_the_first() -> Result<(), Failure> {
    run(async {
        let first = Scene::usual().await?;
        let names = first.names.clone();
        // The second wall is a consumer of a product of its own (founded as a project, its agent kind stated by the same attribute): that
        // product declares plain at version 1 describing no field, while the first wall's product declares it describing the stamp. A
        // product's consumers all hold the product's version, so the two bodies live in two products, not in one.
        let second = first.beside().await?;
        ok(second.writer.apply(second.setup()?).await, "the second wall declares the attributes")?;
        let _tag = second.hold(TAG, tag(&names)?).await?;
        let _register = second.hold(REGISTER, registering(&names, &note(&names))?).await?;
        let _plain = second.hold(PLAIN, plain(&[])?).await?;
        let (before, theirs) = (first.fact_rows(&first.writer).await?, second.fact_rows(&second.writer).await?);
        ok(first.writer.apply(both(&first, "a", names.note, names.stamp)?).await, "the wall whose plain kind describes the stamp applies the act")?;
        denied(second.writer.apply(both(&second, "a", names.note, names.stamp)?).await, &not_in_kind(), "the wall whose plain kind describes none refuses the same act")?;
        let (one, two) = (first.fact_rows(&first.writer).await?, second.fact_rows(&second.writer).await?);
        support::say!("[isolated] the first wall holds {} action and {} transaction facts after the act, the second {} and {}; before it the first held {} and {}", one.0.len(), one.1.len(), two.0.len(), two.1.len(), before.0.len(), before.1.len());
        if one.0.len() == before.0.len().checked_add(1).ok_or_else(|| Failure::overflow("a count"))? && one.1.len() == before.1.len().checked_add(1).ok_or_else(|| Failure::overflow("a count"))? && two == theirs { Ok(()) } else { Err(Failure::unequal("the act facts of the first wall, one more of each, and of the second, as they were", &(&before, &theirs), &(&one, &two))) }
    })
}

#[test]
fn connected_a_described_fact_keeps_the_type_its_attribute_is_declared_with_and_a_kind_describes_only_what_the_wall_declares() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        let number = base::fact::FactValue::number(7);
        let wrong = scene.registers("a")?.action_stating(engine::command::ActFact::new(names.note, number));
        let refused = scene.writer.apply(wrong).await?;
        let cause = match refused {
            Outcome::Refused(done) => done.cause(),
            Outcome::Repeated(done) => done.cause(),
            other @ (Outcome::Applied(_) | Outcome::Unproven(_)) => return Err(Failure::unrefused(&Cause::Declaration(Declaration::ValueTypeMismatch), &other)),
        };
        support::say!("[connected] a described attribute stated with the wrong type is refused {} ({cause:?}); the kind never replaces the wall's declaration", cause.code());
        let declared = Cause::Declaration(Declaration::ValueTypeMismatch);
        if cause != declared {
            return Err(Failure::unrefused(&declared, &cause));
        }
        let transaction: Vec<Uuid> = Held::Transaction(scene.version_of(PLAIN, plain(&stamp(&names))?)?).named_attributes();
        let operation: Vec<Uuid> = Held::Operation(scene.version_of(REGISTER, registering(&names, &note(&names))?)?).named_attributes();
        support::say!("[connected] Held::named_attributes: transaction kind {transaction:?}, operation kind {operation:?}");
        if transaction == vec![names.stamp] && operation == vec![names.note] { Ok(()) } else { Err(Failure::unequal("the attributes the kinds name, those they were made with", &([names.stamp], [names.note]), &(&transaction, &operation))) }
    })
}

#[test]
fn immutable_the_attributes_are_part_of_the_version_a_refused_act_changes_nothing_and_a_fact_changed_around_the_engine_is_found_by_the_seal() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        let (one, two) = (plain(&stamp(&names))?, plain(&[])?);
        if tokens(&one) == tokens(&two) || Shelf::<Transaction>::of(scene.pwriter.wall()).declared(PLAIN, one)?.1.encoded() == Shelf::<Transaction>::of(scene.pwriter.wall()).declared(PLAIN, two)?.1.encoded() {
            return Err(Failure::unequal("the bodies of two kinds that differ only in their attributes", &"two bodies", &"one body"));
        }
        ok(scene.writer.apply(both(&scene, "a", names.note, names.stamp)?).await, "an applied act")?;
        let before = image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(both(&scene, "b", names.note, names.stray)?).await, &not_in_kind(), "a refused act")?;
        let after = image(&scene.lane.walls, &scene.writer).await?;
        if before.units != after.units || before.versions != after.versions || before.facts != after.facts {
            return Err(Failure::unequal("the units, versions and facts after a refused act", &before, &after));
        }
        let clean = scene.findings().await?;
        let touched = scene.forge_transaction_fact(names.stamp).await?;
        let found = scene.findings().await?;
        support::say!("[immutable] seal findings {clean} before, {found} after {touched} transaction fact rows were changed around the engine");
        if clean == 0 && touched == 1 && found > clean { Ok(()) } else { Err(Failure::unequal("the seal's findings before, the rows touched, and the findings after", &(0_i32, 1_i32, "more"), &(clean, touched, found))) }
    })
}

#[test]
fn ssot_the_kind_version_in_force_on_the_wall_is_the_one_list_of_attributes_a_fact_is_held_to_and_a_move_changes_it_for_the_next_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let names = scene.names.clone();
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes")?;
        let (tags, register) = (scene.version_of(TAG, tag(&names)?)?, scene.version_of(REGISTER, registering(&names, &note(&names))?)?);
        scene.declare(&tags).await?;
        scene.declare(&register).await?;
        ok(scene.writer.apply(scene.moving(&tags)?).await, "the tag kind")?;
        ok(scene.writer.apply(scene.moving(&register)?).await, "the register kind")?;
        let (shelf, one) = Shelf::<Transaction>::of(scene.pwriter.wall()).declared(PLAIN, plain(&stamp(&names))?)?;
        let two = shelf.declared(PLAIN, plain(&[])?)?.1;
        scene.declare(&one).await?;
        scene.declare(&two).await?;
        ok(scene.writer.apply(scene.moving(&one)?).await, "the wall moves to the version that describes the stamp")?;
        ok(scene.writer.apply(both(&scene, "a", names.note, names.stamp)?).await, "the stamp is described at version 1")?;
        ok(scene.writer.apply(scene.moving(&two)?).await, "the wall moves to the version that describes none")?;
        denied(scene.writer.apply(both(&scene, "b", names.note, names.stamp)?.transaction_under(PLAIN, 2)?).await, &not_in_kind(), "the same fact at version 2, which no longer describes it")?;
        support::say!("[ssot] version {} described the stamp and version {} does not; only the version in force answers", one.version(), two.version());
        Ok(())
    })
}

#[test]
fn concurrent_forty_acts_on_one_wall_at_once_apply_exactly_the_described_ones_and_refuse_the_others_with_their_cause() -> Result<(), Failure> {
    run(async {
        let scene = Arc::new(Scene::usual().await?);
        let names = scene.names.clone();
        let stamp_was = scene.facts_of(names.stamp).await?;
        let barrier = Arc::new(Barrier::new(41));
        let mut callers = Vec::new();
        for caller in 0..40_usize {
            let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
            callers.push(tokio::spawn(async move {
                let transaction = if caller % 2 == 0 { names.stamp } else { names.stray };
                let call = both(&scene, "c", names.note, transaction)?;
                let _wait = barrier.wait().await;
                Ok::<_, Failure>((caller, scene.writer.apply(call).await))
            }));
        }
        let _wait = barrier.wait().await;
        let (mut applied_even, mut refused_odd, mut wrong) = (0_usize, 0_usize, 0_usize);
        for caller in callers {
            let (who, outcome) = caller.await??;
            match (who % 2 == 0, outcome) {
                (true, Ok(Outcome::Applied(_))) => applied_even = applied_even.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                (false, Ok(Outcome::Refused(done))) if done.cause() == not_in_kind() => refused_odd = refused_odd.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                (false, Ok(Outcome::Repeated(done))) if done.cause() == not_in_kind() => refused_odd = refused_odd.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                (_, other) => {
                    wrong = wrong.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?;
                    support::say!("[concurrent] unexpected {other:?}");
                }
            }
        }
        let stamps = delta(scene.facts_of(names.stamp).await?, stamp_was)?;
        support::say!("[concurrent] 40 acts at once: {applied_even} described applied, {refused_odd} undescribed refused with their cause, {wrong} other; stamp facts stored {stamps:?}");
        if applied_even == 20 && refused_odd == 20 && wrong == 0 && stamps == (0, 20) { Ok(()) } else { Err(Failure::unequal("the acts applied, refused and answered otherwise, and the stamps stored", &(20_i32, 20_i32, 0_i32, (0_i32, 20_i32)), &(applied_even, refused_odd, wrong, stamps))) }
    })
}

#[test]
fn compile_proof_a_transaction_kind_and_an_operation_kind_cannot_be_made_without_stating_their_attributes() -> Result<(), Failure> {
    crate::programs::all(
        "act_facts",
        &[
            "a-transaction-kind-without-its-attributes.rs",
            "a-transaction-kind-with-its-attributes-compiles.rs",
            "an-operation-kind-without-its-attributes.rs",
            "an-operation-kind-with-its-attributes-compiles.rs",
            "a-transaction-kind-states-its-attributes-with-their-marks.rs",
        ],
    )
}

#[test]
fn load_three_hundred_acts_each_stating_two_described_facts_all_apply_and_a_body_of_a_hundred_attributes_reads_back_whole() -> Result<(), Failure> {
    run(async {
        let scene = Scene::usual().await?;
        let names = scene.names.clone();
        let stamp_was = scene.facts_of(names.stamp).await?;
        let (mut with, mut without) = (Vec::new(), Vec::new());
        let started = Instant::now();
        for each in 0..300_usize {
            let label = format!("unit {each}");
            let at = Instant::now();
            ok(scene.writer.apply(both(&scene, &label, names.note, names.stamp)?).await, "an act with two described facts")?;
            with.push(at.elapsed().as_micros());
            let at = Instant::now();
            ok(scene.writer.apply(scene.registers(&label)?.transaction_under(PLAIN, 1)?).await, "an act with none")?;
            without.push(at.elapsed().as_micros());
        }
        let total = started.elapsed().as_millis();
        let (p99_with, p99_without) = (crate::scene::p99(&mut with)?, crate::scene::p99(&mut without)?);
        support::say!("[load] 300 acts with two described facts and 300 with none: {total} ms in all; p99 {p99_with} us with, {p99_without} us without");
        let many: Vec<(Uuid, Sensitivity)> = (0_i32..100_i32).map(|_each| (id::issue(), Sensitivity::NotSensitive)).collect();
        let body = plain(&many)?;
        let unit::shelf::Stored::Transaction(read) = unit::shelf::Stored::of(unit::shelf::Class::Transaction.number(), PLAIN, 1, &tokens(&body))? else { return Err(Failure::unequal("the class a transaction body is read back as", &"Transaction", &"another class")) };
        support::say!("[load] a body of {} attributes read back whole: {}", many.len(), read.body() == &body);
        if read.body() == &body && delta(scene.facts_of(names.stamp).await?, stamp_was)? == (0, 300) { Ok(()) } else { Err(Failure::unequal("a body of a hundred attributes read back, and three hundred stamps stored", &body, read.body())) }
    })
}
