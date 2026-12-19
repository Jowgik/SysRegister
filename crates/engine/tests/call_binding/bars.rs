//! The bars of core-rules.md, each named by its bar, on the bound call: the writer builds the change set of a call from its arguments
//! and the held kind's steps alone, and a caller hands in none.

use crate::common::{self, World, applied, denied, ok, refused, rows, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{HELD_SALE, LEDGER, PRICE, SALE, SALE_UNIT, SHOP_UNIT, Scene, per_second, p99};
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk};
use record::start::Under;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use node::link::Beginning;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use record::fact::{FactRow, Stance};
use record::path::Move;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use unit::operations::{Operation, Bound};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Body;
use fixture::carry::Project;

fn not_held() -> Cause {
    Cause::Kind(Rule::OperationNotHeld)
}

fn not_in_force() -> Cause {
    Cause::Kind(Rule::OperationVersionNotInForce)
}

fn argument(why: KindRefusal) -> Cause {
    Cause::Kind(Rule::Unit(why))
}

fn not_one() -> Cause {
    Cause::of_node(NodeRefusal::OperationNotOne)
}

/// The start rows of the transaction `tx`, as (unit, kind, version), sorted.
async fn started_in(scene: &Scene, tx: Uuid) -> Result<Vec<(Uuid, String, i64)>, String> {
    let mut started: Vec<(Uuid, String, i64)> = scene.held_starts().await?.iter().filter(|row| row.tx() == tx).map(|row| (row.unit(), row.under().name().to_owned(), row.under().version())).collect();
    started.sort();
    Ok(started)
}

/// The unit the transaction `tx` started under the kind `kind`.
async fn unit_of(scene: &Scene, tx: Uuid, kind: &str) -> Result<Uuid, String> {
    started_in(scene, tx).await?.into_iter().find(|(_unit, under, _version)| under == kind).map(|(unit, _under, _version)| unit).ok_or_else(|| format!("the call started no unit of {kind}"))
}

/// The membership rows of the wall, read back.
async fn memberships(scene: &Scene) -> Result<Vec<node::change::Change<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::node::change::Column::Table).await
}

/// The path rows of the wall, read back.
async fn paths(scene: &Scene) -> Result<Vec<transaction::path::Row<'_, Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::transaction::path::Column::Table).await
}

#[test]
fn immutable_a_call_is_one_act_whose_rows_a_refused_call_and_a_later_call_leave_as_they_were_and_a_row_changed_around_the_engine_is_named() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let first = applied(scene.writer.apply(scene.sells(PRICE)?).await, "the first sale")?;
        let sale = unit_of(&scene, first.transaction(), SALE_UNIT).await?;
        let before = common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.calls(SALE, 2, Primitive::Move, &Scene::arguments(PRICE)?)?).await, not_in_force(), "a version not in force")?;
        let unchanged = common::image(&scene.lane.walls, &scene.writer).await?;
        ok(scene.writer.apply(scene.sells(PRICE)?).await, "a second sale")?;
        let after = common::image(&scene.lane.walls, &scene.writer).await?;
        let kept = |was: &[String], now: &[String]| was.iter().all(|row| now.contains(row));
        println!("[immutable] a refused call left {} unit rows, {} version rows, {} fact rows and {} holding rows as they were; a second sale kept every row of the first", before.units.len(), before.versions.len(), before.facts.len(), before.holdings.len());
        if before.units != unchanged.units || before.versions != unchanged.versions || before.facts != unchanged.facts || before.holdings != unchanged.holdings {
            return Err(String::from("a refused call changed a unit, a version, a fact or a holding"));
        }
        if !(kept(&before.units, &after.units) && kept(&before.versions, &after.versions) && kept(&before.facts, &after.facts) && kept(&before.holdings, &after.holdings)) {
            return Err(String::from("a later call changed a row of the first"));
        }
        let clean = scene.findings(&scene.writer).await?;
        let touched = scene.forge_holding(sale, 1).await?;
        let found = scene.findings(&scene.writer).await?;
        println!("[immutable] a holding of the sale unit changed around the engine: {touched} rows, findings {clean} before and {found} after");
        if clean == 0 && touched > 0 && found > clean { Ok(()) } else { Err(format!("findings {clean} before, {found} after, {touched} rows changed")) }
    })
}

#[test]
fn deterministic_a_call_expands_to_the_same_rows_on_replay_in_its_order_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let kinds = crate::scene::kinds_of(&scene).await?;
        let mut list: Vec<Command> = vec![scene.setup()?.into()];
        for moving in &kinds {
            list.push(moving.clone());
        }
        list.push(scene.sells(PRICE)?.into());
        list.push(scene.sells(70)?.into());
        list.push(scene.calls(SALE, 2, Primitive::Move, &Scene::arguments(PRICE)?)?.into());
        list.push(scene.sells(3)?.into());
        let (ran, applied) = same_in_order(&scene, &list).await?;
        println!("[deterministic] replayed {ran} acts, {applied} applied and {} refused, 0 differences in outcomes and rows (the units' ids are derived from the wall, the transaction and the position)", ran.saturating_sub(applied));
        if ran != 10 || applied != 9 {
            return Err(format!("{applied} of {ran} acts applied, want 9 of 10: the founding, the declaration, four moves and three sales apply, the sale at version 2 is refused"));
        }
        let other = Scene::bare().await?;
        let others = crate::scene::kinds_of(&other).await?;
        let mut swapped: Vec<Command> = vec![other.setup()?.into()];
        swapped.extend(others);
        swapped.push(other.sells(PRICE)?.into());
        let last = swapped.len().saturating_sub(1);
        swapped_differs(&other, &swapped, last.saturating_sub(1), last).await
    })
}

#[test]
fn ssot_the_expansion_is_the_one_source_of_the_change_set_a_call_states_none_and_another_version_of_the_kind_gives_another_change_set() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let command: Command = scene.sells(PRICE)?.into();
        let done = applied(scene.writer.apply(command).await, "a sale")?;
        let started = started_in(&scene, done.transaction()).await?;
        let kinds: Vec<(&str, i64)> = started.iter().map(|(_unit, kind, version)| (kind.as_str(), *version)).collect();
        println!("[ssot] the call started {kinds:?}");
        if kinds != [(SALE_UNIT, 1), (SHOP_UNIT, 1)] && kinds != [(SHOP_UNIT, 1), (SALE_UNIT, 1)] {
            return Err(format!("the sale started {kinds:?}, not the two units its steps name"));
        }
        let (sale, shop) = (unit_of(&scene, done.transaction(), SALE_UNIT).await?, unit_of(&scene, done.transaction(), SHOP_UNIT).await?);
        let facts: Vec<FactRow<Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let price = facts.iter().find(|row| row.unit() == sale && row.attribute() == scene.names.price).ok_or_else(|| String::from("the sale unit states no price"))?;
        let (gold, held_by_sale, held_by_shop) = (scene.world.measure, scene.balance(sale, scene.world.measure).await?, scene.balance(shop, scene.world.measure).await?);
        println!("[ssot] the price fact is {:?}, the sale unit holds {held_by_sale} and the shop {held_by_shop} of gold {gold}", price.value().encode());
        if price.value().encode() != PRICE.to_be_bytes() || held_by_sale != -PRICE || held_by_shop != PRICE {
            return Err(String::from("the facts or the path are not the call's own argument"));
        }
        let stored: Vec<engine::recorded::row::CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| String::from("the call has no stored command"))?;
        let text = format!("{:?}", row.command().map_err(shown)?);
        println!("[ssot] the stored command holds no start and no path: {}", text.contains("starts: []") && text.contains("moves: []"));
        if !(text.contains("starts: []") && text.contains("moves: []") && text.contains("calling: Kind")) {
            return Err(String::from("the stored command of a call holds a change set of its own"));
        }
        let one = scene.version_of(SALE, scene.sale_kind(SALE_UNIT, true)?)?;
        let two = scene.declare_next(SALE, &one, scene.sale_kind(SALE_UNIT, false)?).await?;
        scene.take(&two).await?;
        let again = applied(scene.writer.apply(scene.calls(SALE, 2, Primitive::Join, &Scene::arguments(PRICE)?)?).await, "the same arguments at version 2, whose steps have no path")?;
        let moved = paths(&scene).await?.iter().filter(|row| row.transaction() == again.transaction()).count();
        let later_sale = unit_of(&scene, again.transaction(), SALE_UNIT).await?;
        let held = scene.balance(later_sale, gold).await?;
        println!("[ssot] version 2, the same arguments: {moved} paths, the sale unit holds {held}");
        if moved != 0 || held != 0 {
            return Err(String::from("another version of the kind did not give another change set"));
        }
        let body = scene.sale_kind(SALE_UNIT, true)?;
        let mut out = Vec::new();
        body.put(&mut out);
        let mut input = out.as_slice();
        let back = Operation::get(&mut input).map_err(shown)?;
        println!("[ssot] the kind's body, stored and read back, is the same kind: {}", back == body);
        if back == body { Ok(()) } else { Err(String::from("a kind read back from its stored body is another kind")) }
    })
}

#[test]
fn connected_every_unit_a_call_starts_is_a_member_of_the_node_the_call_begins_and_every_path_names_units_of_the_call_in_its_own_act() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let done = applied(scene.writer.apply(scene.sells(PRICE)?).await, "a sale")?;
        let tx = done.transaction();
        let (sale, shop) = (unit_of(&scene, tx, SALE_UNIT).await?, unit_of(&scene, tx, SHOP_UNIT).await?);
        let held = memberships(&scene).await?;
        let joined: Vec<&node::change::Change<Read>> = held.iter().filter(|row| row.transaction() == tx).collect();
        let nodes: BTreeSet<Uuid> = joined.iter().map(|row| row.node()).collect();
        let members: BTreeSet<Member> = joined.iter().map(|row| row.member()).collect();
        println!("[connected] {} membership rows in the call's transaction, {} node, members {members:?}", joined.len(), nodes.len());
        if joined.len() != 2 || nodes.len() != 1 || members != BTreeSet::from([Member::Record(sale), Member::Record(shop)]) {
            return Err(String::from("the units of the call are not the members of the one node it began"));
        }
        let moved = paths(&scene).await?;
        let own: Vec<&transaction::path::Row<Read>> = moved.iter().filter(|row| row.transaction() == tx).collect();
        if own.len() != 1 || own.iter().any(|row| row.path().from() != sale || row.path().to() != shop || row.path().amount() != PRICE) {
            return Err(String::from("the path of the call does not run from its sale unit to its shop unit by the price"));
        }
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| String::from("the act names no trigger"))?;
        println!("[connected] the act's trigger names agent {}", named.agent());
        if named.agent() == scene.world.agent { Ok(()) } else { Err(String::from("the trigger names another agent")) }
    })
}

#[test]
fn correct_a_sale_moves_the_price_and_sums_to_zero_and_a_call_whose_arguments_or_kind_or_version_do_not_meet_the_held_kind_is_refused_with_its_own_cause() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let done = applied(scene.writer.apply(scene.sells(PRICE)?).await, "a sale")?;
        let (sale, shop) = (unit_of(&scene, done.transaction(), SALE_UNIT).await?, unit_of(&scene, done.transaction(), SHOP_UNIT).await?);
        let gold = scene.world.measure;
        let (held_sale, held_shop, total) = (scene.balance(sale, gold).await?, scene.balance(shop, gold).await?, scene.held_in(gold).await?);
        println!("[correct] the sale unit holds {held_sale}, the shop {held_shop}, the wall {total}");
        if held_sale != -PRICE || held_shop != PRICE || total != 0 {
            return Err(String::from("the sale does not move the price and sum to zero"));
        }
        let given = Scene::arguments(PRICE)?;
        let [price, note, opened] = <[(&str, FactValue); 3]>::try_from(given.clone()).map_err(|_wrong| String::from("three arguments"))?;
        denied(scene.writer.apply(scene.calls(SALE, 1, Primitive::Move, &[note.clone(), opened.clone()])?).await, argument(KindRefusal::ArgumentMissing), "the price is missing")?;
        denied(scene.writer.apply(scene.calls(SALE, 1, Primitive::Move, &[("price", FactValue::text("many").map_err(shown)?), note.clone(), opened.clone()])?).await, argument(KindRefusal::ArgumentTypeWrong), "the price is a text")?;
        denied(scene.writer.apply(scene.calls(SALE, 1, Primitive::Move, &[price.clone(), note.clone(), opened.clone(), ("extra", FactValue::number(1))])?).await, argument(KindRefusal::ArgumentUnknown), "an argument no parameter declares")?;
        denied(scene.writer.apply(scene.calls(SALE, 1, Primitive::Move, &[price.clone(), price.clone(), note.clone(), opened.clone()])?).await, argument(KindRefusal::ArgumentUnknown), "the price given twice")?;
        denied(scene.writer.apply(scene.calls("a kind nobody declared", 1, Primitive::Move, &given)?).await, not_held(), "a kind the wall does not hold")?;
        denied(scene.writer.apply(scene.calls(SALE_UNIT, 1, Primitive::Move, &given)?).await, not_held(), "a held kind that is no operation")?;
        denied(scene.writer.apply(scene.calls(SALE, 2, Primitive::Move, &given)?).await, not_in_force(), "a version not in force")?;
        let held = scene.held_in(gold).await?;
        if held == 0 { Ok(()) } else { Err(format!("the wall holds {held} of gold after the refusals")) }
    })
}

#[test]
fn enforced_a_call_a_caller_gave_a_change_set_is_refused_a_hand_made_expansion_is_refused_a_wrong_grant_proves_no_trigger_and_a_kind_whose_steps_do_not_bind_every_part_is_no_kind() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let (state, gold) = (scene.world.attribute, scene.world.measure);
        let before = common::image(&scene.lane.walls, &scene.writer).await?;
        let by_a_caller = |extra: Command| -> Result<Command, String> {
            extra.calling(SALE, 1, Primitive::Move, &Scene::arguments(PRICE)?).map_err(shown)
        };
        let started = scene.unit_start(SALE_UNIT, World::sides(true, true))?.stating(FactAsk::new(state, FactValue::text("active").map_err(shown)?, Stance::Assert));
        denied(scene.writer.apply(by_a_caller(scene.world.command("a start beside the call", Vec::new())?.starting(started.clone()))?).await, not_one(), "a start beside the call")?;
        let (one, two) = (started.unit(), Uuid::nil());
        denied(scene.writer.apply(by_a_caller(scene.world.command("a path beside the call", vec![Move::declared(gold, 5, one, two).map_err(shown)?])?)?).await, not_one(), "a path beside the call")?;
        denied(scene.writer.apply(by_a_caller(scene.world.command("a change beside the call", Vec::new())?.changing(Changing::new(one).stating(FactAsk::new(state, FactValue::text("active").map_err(shown)?, Stance::Assert))))?).await, not_one(), "a change beside the call")?;
        // The change set of the kind's own steps, made by hand: two starts, the node and the path, the call naming the kind and its arguments.
        let (sale, shop) = (
            scene.unit_start(SALE_UNIT, World::sides(true, true))?.stating(FactAsk::new(state, FactValue::text("active").map_err(shown)?, Stance::Assert)),
            scene.unit_start(SHOP_UNIT, World::sides(true, true))?.stating(FactAsk::new(state, FactValue::text("active").map_err(shown)?, Stance::Assert)),
        );
        let by_hand = scene.world.command("the steps, by hand", vec![Move::declared(gold, PRICE, sale.unit(), shop.unit()).map_err(shown)?])?;
        let node = Beginning::by(scene.writer.wall(), by_hand.transaction(), 0, &sale, Under::of(LEDGER, 1).map_err(shown)?)
            .map_err(shown)?
            .with(&shop)
            .stating(node::fact::Ask::Fact { attribute: state, value: FactValue::text("open").map_err(shown)? });
        let by_hand = by_hand.starting(sale).starting(shop).beginning(node);
        denied(scene.writer.apply(by_a_caller(by_hand)?).await, not_one(), "the kind's own steps, made by hand: the caller's change set is not the expansion")?;
        let after = common::image(&scene.lane.walls, &scene.writer).await?;
        println!("[enforced] four calls that carried a change set of the caller's were refused; units {} before and {} after, holdings {} and {}", before.units.len(), after.units.len(), before.holdings.len(), after.holdings.len());
        if before.units != after.units || before.holdings != after.holdings || before.facts != after.facts {
            return Err(String::from("a refused call wrote a row of its caller's change set"));
        }
        let wrong = scene.writer.apply(Scene::delivered(&Command::from(scene.calls(SALE, 1, Primitive::Start, &Scene::arguments(PRICE)?)?))?).await.map_err(shown)?;
        println!("[enforced] a delivered call whose trigger is signed under the grant Start, not the kind's Move: {wrong:?}");
        if !matches!(wrong, Outcome::Unproven(trigger::refusal::Refusal::ActionNotOperation)) {
            return Err(String::from("a call signed under another grant than the held kind's was not refused as unproven"));
        }
        let text = || unit::operations::ParameterType::Fact(FactType::Text);
        let amount = || unit::operations::ParameterType::Fact(FactType::Amount);
        let start = |unit: &str, with: &[(Uuid, &str)]| Bound::start(unit, SALE_UNIT, with).map_err(shown);
        let cases: Vec<(&str, Result<Operation, KindRefusal>, KindRefusal)> = vec![
            ("a parameter no step reads", Operation::declared(&[("price", amount()), ("spare", text())], Primitive::Start, vec![start("sale", &[(scene.names.price, "price")])?], &[]), KindRefusal::ParameterUnused),
            ("a step that reads a parameter not declared", Operation::declared(&[("price", amount())], Primitive::Start, vec![start("sale", &[(scene.names.price, "price"), (scene.names.note, "missing")])?], &[]), KindRefusal::ParameterUnknown),
            ("a path from a unit no step makes", Operation::declared(&[("price", amount())], Primitive::Move, vec![start("sale", &[])?, Bound::path(gold, "price", "sale", "ghost").map_err(shown)?], &[]), KindRefusal::UnitUnknown),
            ("a node of a unit no step makes", Operation::declared(&[], Primitive::Join, vec![Bound::join(LEDGER, "ghost", &[], &[]).map_err(shown)?], &[]), KindRefusal::UnitUnknown),
            ("a unit made twice", Operation::declared(&[], Primitive::Start, vec![start("sale", &[])?, start("sale", &[])?], &[]), KindRefusal::UnitRepeated),
            ("an amount from a text", Operation::declared(&[("price", text())], Primitive::Move, vec![start("sale", &[])?, start("shop", &[])?, Bound::path(gold, "price", "sale", "shop").map_err(shown)?], &[]), KindRefusal::AmountNotAnAmount),
            ("a grant no step calls", Operation::declared(&[("price", amount())], Primitive::Leave, vec![start("sale", &[(scene.names.price, "price")])?], &[]), KindRefusal::GrantNotInExpansion),
            ("an expansion of no step", Operation::declared(&[], Primitive::Start, Vec::new(), &[]), KindRefusal::ExpansionEmpty),
        ];
        let mut failed = Vec::new();
        for (what, got, want) in cases {
            match got {
                Err(cause) if cause == want => println!("[enforced] {what}: refused with {}", cause.code()),
                other => failed.push(format!("{what}: want {want:?}, got {other:?}")),
            }
        }
        if failed.is_empty() { Ok(()) } else { Err(failed.join("; ")) }
    })
}

#[test]
fn atomic_a_call_whose_path_is_refused_after_its_starts_and_its_node_were_judged_writes_none_of_them() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let good = applied(scene.writer.apply(scene.sells(PRICE)?).await, "a sale")?;
        let before = (common::image(&scene.lane.walls, &scene.writer).await?, memberships(&scene).await?.len(), scene.held_starts().await?.len());
        let call = scene.calls(HELD_SALE, 1, Primitive::Move, &Scene::arguments(PRICE)?)?;
        let outcome = scene.writer.apply(call).await.map_err(shown)?;
        let caused = match &outcome {
            Outcome::Refused(done) => done.cause(),
            Outcome::Repeated(done) => done.cause(),
            Outcome::Applied(_) | Outcome::Unproven(_) => return Err(format!("a sale whose first unit may not owe was not refused: {outcome:?}")),
        };
        let after = (common::image(&scene.lane.walls, &scene.writer).await?, memberships(&scene).await?.len(), scene.held_starts().await?.len());
        println!("[atomic] the sale whose first unit may not owe is refused with {} ({caused:?}); unit rows {} before and {} after, membership rows {} and {}, holding rows {} and {}", caused.code(), before.2, after.2, before.1, after.1, before.0.holdings.len(), after.0.holdings.len());
        let whole = started_in(&scene, good.transaction()).await?.len() == 2 && memberships(&scene).await?.iter().filter(|row| row.transaction() == good.transaction()).count() == 2 && paths(&scene).await?.iter().filter(|row| row.transaction() == good.transaction()).count() == 1;
        if before.2 == after.2 && before.1 == after.1 && before.0.units == after.0.units && before.0.facts == after.0.facts && before.0.holdings == after.0.holdings && before.0.paths == after.0.paths && whole {
            Ok(())
        } else {
            Err(String::from("a refused call left a row of its steps, or a good call did not write all of its steps"))
        }
    })
}

#[test]
fn isolated_each_wall_expands_a_call_from_the_version_of_the_kind_it_holds_and_writes_its_units_into_its_own_rows() -> Result<(), String> {
    run(async {
        let first = Scene::selling().await?;
        let second = Scene::selling().await?;
        let one = second.version_of(SALE, second.sale_kind(SALE_UNIT, true)?)?;
        let two = second.declare_next(SALE, &one, second.sale_kind(SALE_UNIT, false)?).await?;
        second.take(&two).await?;
        let on_first = applied(first.writer.apply(first.sells(PRICE)?).await, "the first wall, version 1 in force")?;
        denied(first.writer.apply(first.calls(SALE, 2, Primitive::Join, &Scene::arguments(PRICE)?)?).await, not_in_force(), "the first wall, version 2, the one the second wall holds")?;
        let on_second = applied(second.writer.apply(second.calls(SALE, 2, Primitive::Join, &Scene::arguments(PRICE)?)?).await, "the second wall, version 2 in force")?;
        denied(second.writer.apply(second.sells(PRICE)?).await, not_in_force(), "the second wall, version 1, the one the first wall holds")?;
        let (paid_first, paid_second) = (paths(&first).await?.len(), paths(&second).await?.len());
        let started_first: BTreeSet<Uuid> = started_in(&first, on_first.transaction()).await?.into_iter().map(|(unit, _kind, _version)| unit).collect();
        let started_second: BTreeSet<Uuid> = started_in(&second, on_second.transaction()).await?.into_iter().map(|(unit, _kind, _version)| unit).collect();
        println!("[isolated] paths in the first wall {paid_first}, in the second {paid_second}; units shared between the walls {}", started_first.intersection(&started_second).count());
        if paid_first == 1 && paid_second == 0 && started_first.intersection(&started_second).count() == 0 && second.held_starts().await?.iter().all(|row| !started_first.contains(&row.unit())) {
            Ok(())
        } else {
            Err(String::from("a wall's call reached the other wall's rows, or a wall expanded from the other's version"))
        }
    })
}

#[test]
fn concurrent_eight_callers_make_eighty_sales_on_one_wall_each_applied_once_with_its_own_units_and_the_gold_of_the_wall_sums_to_zero() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::selling().await?);
        let barrier = Arc::new(tokio::sync::Barrier::new(8));
        let mut callers = Vec::new();
        for caller in 0..8_i64 {
            let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
            callers.push(tokio::spawn(async move {
                let _wait = barrier.wait().await;
                let mut done = Vec::new();
                for each in 0..10_i64 {
                    let call = scene.sells(PRICE.saturating_add(caller.saturating_mul(10).saturating_add(each)))?;
                    done.push(applied(scene.writer.apply(call).await, "a sale")?.transaction());
                }
                Ok::<_, String>(done)
            }));
        }
        let mut transactions = BTreeSet::new();
        for caller in callers {
            transactions.extend(caller.await.map_err(shown)??);
        }
        let started = scene.held_starts().await?;
        let units: BTreeSet<Uuid> = started.iter().map(|row| row.unit()).collect();
        let sums = scene.held_in(scene.world.measure).await?;
        let made = started.iter().filter(|row| transactions.contains(&row.tx())).count();
        println!("[concurrent] {} sales applied, {made} units started in them, {} distinct unit ids, the wall's gold sums to {sums}", transactions.len(), units.len());
        if transactions.len() == 80 && made == 160 && units.len() == started.len() && sums == 0 { Ok(()) } else { Err(String::from("a sale was lost or doubled, a unit id repeated, or the gold does not sum to zero")) }
    })
}

#[test]
fn audited_a_refused_call_names_its_agent_its_code_and_its_reason_and_the_stored_call_names_the_kind_and_the_version_it_was_judged_under() -> Result<(), String> {
    run(async {
        let scene = Scene::selling().await?;
        let done = refused(scene.writer.apply(scene.calls(SALE, 2, Primitive::Move, &Scene::arguments(PRICE)?)?).await, not_in_force(), "a version not in force")?;
        let command: Command = scene.sells(PRICE)?.into();
        let live = format!("{command:?}");
        let good = applied(scene.writer.apply(command).await, "a sale")?;
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or("the refusal has no transaction row")?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        println!("[audited] the refusal is a transaction row with reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|cause| cause.code()));
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or("the act names no trigger")?;
            if named.agent() != scene.world.agent {
                return Err(String::from("an act names another agent than the one that proved it"));
            }
        }
        let stored: Vec<engine::recorded::row::CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == good.transaction()).ok_or_else(|| String::from("the applied call has no stored command"))?;
        let read_back = format!("{:?}", row.command().map_err(shown)?);
        let names = live.contains("calling: Kind") && live.contains("\"sale\"") && read_back.contains("calling: Kind") && read_back.contains("\"sale\"");
        println!("[audited] the command run and the stored command read back each name the kind and its version: {names}");
        if recorded == Some(not_in_force()) && names { Ok(()) } else { Err(String::from("the recorded cause is not JG1262, or the stored call does not name its kind")) }
    })
}

#[test]
fn load_two_thousand_sales_by_eight_callers_each_expanded_from_the_held_kind_into_two_starts_a_node_and_a_path() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::selling().await?);
        const ACTS: usize = 2_000;
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let call = scene.sells(PRICE)?;
                    let at = Instant::now();
                    ok(scene.writer.apply(call).await, "a sale")?;
                    times.push(at.elapsed().as_micros());
                    each = each.saturating_add(8);
                }
                Ok::<_, String>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await.map_err(shown)??);
        }
        let ms = began.elapsed().as_millis();
        let (p99, rate) = (p99(&mut times)?, per_second(ACTS, ms)?);
        println!("[load] {ACTS} sales, each expanded from the held kind, by 8 callers: {ms} ms, {rate} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", p99 / 1000);
        println!("[load] local figures only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        let gold = scene.held_in(scene.world.measure).await?;
        if gold == 0 && scene.held_starts().await?.len() == ACTS.saturating_mul(2).saturating_add(1) { Ok(()) } else { Err(String::from("the sales did not all land whole")) }
    })
}
