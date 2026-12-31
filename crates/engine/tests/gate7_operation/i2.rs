//! Item 2: value balances per measure across the act, whatever kinds hold it (design.md section 5, "Each measure sums to zero per act",
//! and section 6, step 6, "Zero-sum per measure"). A path lowers one holding and raises another, so through the writer a path always
//! sums to zero in its measure; the judge still holds each leg to a measure its unit's kind declares and sums each measure on its own,
//! which the checks of the pure judge show with legs no path makes.

use crate::common::{applied, denied, ok, refused, rows, run, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{BUYER, DRAWER, SETTLE, SETTLE_BRONZE, SETTLE_SILVER, Scene, TAG, meets_floor, p99, per_second, settle, tag, totals, valued};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::kind_rules::act_plan::{ActPlan, Under};
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use engine::outcome::Outcome;
use record::path::Move;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::access::Access;
use unit::records::{Entity, Sensitivity};
use unit::transactions::{Effect, Transaction};
use unit::shelf::{Body, Shelf};
use fixture::carry::Project;
use engine::kind_rules::kinds::HeldKind;

fn unbalanced() -> Cause {
    Cause::Kind(Rule::LegsNotBalanced)
}

/// The refusal of a leg in a measure the unit's kind declares value in but does not name (JG1212).
fn not_its_measure() -> Cause {
    Cause::Kind(Rule::Unit(unit::refusal::Refusal::MeasureNotInKind))
}

/// The refusal of a leg on a unit whose kind holds no value (JG1236): such a kind declares no measure.
fn no_value() -> Cause {
    Cause::Kind(Rule::Unit(unit::refusal::Refusal::ValueNotDeclared))
}

/// The source text of a file of the engine crate.
fn source(path: &str) -> Result<String, Failure> {
    let file = std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")));
    std::fs::read_to_string(&file).map_err(|why| Failure::file(&file, why))
}

/// The source text of a file of the engine crate that is split by duty: the index, then every file of the folder of its name
/// and of the folders in it.
fn split(path: &str) -> Result<String, Failure> {
    let mut text = source(&format!("{path}.rs"))?;
    let mut folders = vec![std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|why| Failure::file(&folder, why))? {
            let found = entry.map_err(|why| Failure::file(&folder, why))?.path();
            if found.is_dir() {
                folders.push(found);
            } else {
                text.push_str(&std::fs::read_to_string(&found).map_err(|why| Failure::file(&found, why))?);
            }
        }
    }
    Ok(text)
}

/// One path of `amount` of `held` from `from` to `to`.
fn path(held: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Move, Failure> {
    Ok(Move::declared(held, amount, from, to)?)
}

/// The kind `body` named `name` as a wall holds it, for the pure judge.
fn declare(kinds: &WallKinds, name: &str, body: Entity) -> Result<WallKinds, Failure> {
    let wallid = kinds.wall();
    let (_shelf, version) = Shelf::<Entity>::of(wallid).declared(name, body)?;
    let row = Declaration::of(wallid, id::issue(), engine::kind_rules::kinds::Held::stored(<Entity as Body>::CLASS.number(), version.name(), version.version(), &version.encoded())?);
    Ok(kinds.declared(&row)?)
}

/// A wall whose kinds are a "buyer" of gold and silver, a "drawer" and a "vault" of gold, and a "ledger" that holds no value.
fn wall(gold: Uuid, silver: Uuid) -> Result<WallKinds, Failure> {
    let names = crate::scene::Names::new();
    let kinds = WallKinds::of(id::issue());
    let kinds = declare(&kinds, "buyer", valued(&names, gold, false, Sensitivity::NotSensitive)?.measuring(silver)?)?;
    let kinds = declare(&kinds, "drawer", valued(&names, gold, false, Sensitivity::NotSensitive)?)?;
    let kinds = declare(&kinds, "vault", valued(&names, gold, false, Sensitivity::NotSensitive)?)?;
    declare(&kinds, "ledger", tag(&names, Sensitivity::NotSensitive)?)
}

/// A scene whose wall holds the tag, buyer and drawer kinds, with a buyer and a drawer started, both allowed to owe and hold.
async fn paying() -> Result<(Scene, engine::command::Starting, engine::command::Starting), Failure> {
    let scene = Scene::new().await?;
    scene.valued_kinds(Sensitivity::NotSensitive).await?;
    let _settle = scene.hold(SETTLE, settle(&scene.names, BUYER, scene.gold())?).await?;
    let _settle_silver = scene.hold(SETTLE_SILVER, settle(&scene.names, DRAWER, scene.names.silver)?).await?;
    let _settle_bronze = scene.hold(SETTLE_BRONZE, settle(&scene.names, BUYER, scene.names.bronze)?).await?;
    let (buyer, drawer) = (scene.opened(&scene.buyer_one(Sensitivity::NotSensitive)?)?, scene.opened(&scene.drawer_one(Sensitivity::NotSensitive)?)?);
    ok(scene.writer.apply(scene.starts(&buyer)?).await, "a buyer starts")?;
    ok(scene.writer.apply(scene.starts(&drawer)?).await, "a drawer starts")?;
    Ok((scene, buyer, drawer))
}

#[test]
fn immutable_i2_a_refused_value_act_leaves_every_holding_as_it_was_and_a_holding_changed_around_the_engine_is_named_by_the_seal() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let paid = applied(scene.writer.apply(scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?).await, "a path between two kinds")?;
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.pays(scene.names.silver, 5, buyer.unit(), drawer.unit())?).await, &not_its_measure(), "a path in a measure the drawer's kind does not declare")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        let found = scene.findings(&scene.writer).await?;
        if before.holdings != after.holdings || before.paths != after.paths || found != 0 {
            return Err(Failure::unequal("the holdings and paths around a refused value act, and the seal's findings", &(&before, 0_usize), &(&after, found)));
        }
        let commit = scene.commit_of(&scene.writer, paid.transaction()).await?;
        let touched = scene.forge_holding(drawer.unit(), 99).await?;
        let report = scene.report(&scene.writer).await?;
        let want = [Finding::RowChanged { commit, table: SealTable::UnitVersions }];
        support::say!("[immutable_i2] the drawer's holding changed around the engine to 99: {touched} rows, findings {:?}", report.findings());
        if touched > 0 && report.findings() == want { Ok(()) } else { Err(Failure::unequal("the rows touched and the seal's findings", &("over 0", &want), &(touched, report.findings()))) }
    })
}

#[test]
fn deterministic_i2_paths_in_two_measures_between_two_kinds_and_their_refusals_replay_with_the_same_outcomes_and_holdings() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let (tags, buyers, drawers) = (
            scene.version_of(TAG, tag(&scene.names, Sensitivity::NotSensitive)?)?,
            scene.version_of(BUYER, valued(&scene.names, scene.gold(), true, Sensitivity::NotSensitive)?)?,
            scene.version_of(DRAWER, valued(&scene.names, scene.gold(), false, Sensitivity::NotSensitive)?)?,
        );
        scene.declare(&tags).await?;
        scene.declare(&buyers).await?;
        scene.declare(&drawers).await?;
        let (buyer, drawer) = (scene.opened(&scene.buyer_one(Sensitivity::NotSensitive)?)?, scene.opened(&scene.drawer_one(Sensitivity::NotSensitive)?)?);
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&tags)?,
            scene.moving(&buyers)?,
            scene.moving(&drawers)?,
            scene.starts(&buyer)?,
            scene.starts(&drawer)?,
            scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?,
            scene.pays(scene.names.silver, 5, buyer.unit(), drawer.unit())?,
            scene.pays(scene.names.bronze, 5, buyer.unit(), drawer.unit())?,
            scene.pays(scene.gold(), 7, drawer.unit(), buyer.unit())?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic_i2] replayed {ran} acts, {applied} applied and {} refused, 0 differences in outcomes, holdings and paths", ran.checked_sub(applied).ok_or_else(|| Failure::overflow("the acts that ran less the applied"))?);
        if applied != 9 || ran != 11 {
            // The two paths in measures a kind does not declare are refused.
            return Err(Failure::unequal("the acts applied and the acts run", &(9_usize, 11_usize), &(applied, ran)));
        }
        let other = Scene::bare().await?;
        let (tags, buyers) = (other.version_of(TAG, tag(&other.names, Sensitivity::NotSensitive)?)?, other.version_of(BUYER, valued(&other.names, other.gold(), true, Sensitivity::NotSensitive)?)?);
        other.declare(&tags).await?;
        other.declare(&buyers).await?;
        let (one, two) = (other.opened(&other.buyer_one(Sensitivity::NotSensitive)?)?, other.opened(&other.buyer_one(Sensitivity::NotSensitive)?)?);
        let swapped = vec![other.setup()?.into(), other.moving(&tags)?, other.moving(&buyers)?, other.starts(&one)?, other.pays(other.gold(), 5, one.unit(), two.unit())?, other.starts(&two)?];
        swapped_differs(&other, &swapped, 4, 5).await
    })
}

#[test]
fn deterministic_i2_b_a_stored_path_reads_back_as_the_command_that_ran_with_the_same_hash() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let command = scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?;
        let ran = command.hash()?;
        let done = applied(scene.writer.apply(command).await, "a path")?;
        let stored: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| Failure::missing("stored command of the applied path", &(done.transaction(), &stored)))?;
        let again = row.command()?.hash()?;
        support::say!("[deterministic_i2_b] the hash of the command that ran and of the stored command read back are the same: {}", ran == again);
        if ran == again { Ok(()) } else { Err(Failure::unequal("the hash of the stored command read back", &ran, &again)) }
    })
}

#[test]
fn ssot_i2_a_holding_is_what_the_paths_of_its_transactions_sum_to_and_nothing_else() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        for amount in [5_i64, 11, 3] {
            ok(scene.writer.apply(scene.pays(scene.gold(), amount, buyer.unit(), drawer.unit())?).await, "a path")?;
        }
        ok(scene.writer.apply(scene.pays(scene.gold(), 2, drawer.unit(), buyer.unit())?).await, "a path back")?;
        denied(scene.writer.apply(scene.pays(scene.names.silver, 2, drawer.unit(), buyer.unit())?).await, &not_its_measure(), "a refused path that must leave no holding")?;
        let paths: Vec<transaction::path::Row<'_, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::path::Column::Table).await?;
        let held = scene.holdings().await?;
        let applied_txs: std::collections::BTreeSet<Uuid> = held.iter().map(record::value::HoldingRow::tx).collect();
        let mut rebuilt: std::collections::BTreeMap<(Uuid, Uuid), i64> = std::collections::BTreeMap::new();
        for row in paths.iter().filter(|row| applied_txs.contains(&row.transaction())) {
            let each = row.path();
            let from = rebuilt.entry((each.from(), each.measure())).or_insert(0);
            *from = from.checked_sub(each.amount()).ok_or_else(|| Failure::overflow("a holding rebuilt from its paths"))?;
            let to = rebuilt.entry((each.to(), each.measure())).or_insert(0);
            *to = to.checked_add(each.amount()).ok_or_else(|| Failure::overflow("a holding rebuilt from its paths"))?;
        }
        let held_sums: std::collections::BTreeMap<(Uuid, Uuid), i64> = totals(&held)?.into_iter().filter(|(_key, sum)| *sum != 0).collect();
        let rebuilt_sums: std::collections::BTreeMap<(Uuid, Uuid), i64> = rebuilt.into_iter().filter(|(_key, sum)| *sum != 0).collect();
        support::say!("[ssot_i2] holdings rows sum to {held_sums:?}; the paths of the applied transactions rebuild {rebuilt_sums:?}");
        if held_sums == rebuilt_sums && !held_sums.is_empty() { Ok(()) } else { Err(Failure::unequal("the holdings, not empty, against what their history rebuilds", &rebuilt_sums, &held_sums)) }
    })
}

#[test]
fn connected_i2_every_holding_row_and_every_path_row_names_a_transaction_of_the_wall() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        ok(scene.writer.apply(scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?).await, "a path")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let known: std::collections::BTreeSet<Uuid> = headers.iter().map(transaction::Header::id).collect();
        let holdings = scene.holdings().await?;
        let paths: Vec<transaction::path::Row<'_, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::path::Column::Table).await?;
        let orphans = holdings.iter().filter(|row| !known.contains(&row.tx())).count().checked_add(paths.iter().filter(|row| !known.contains(&row.transaction())).count()).ok_or_else(|| Failure::overflow("a count"))?;
        support::say!("[connected_i2] {} holding rows and {} path rows, {orphans} naming no transaction of the wall", holdings.len(), paths.len());
        let stranger = id::issue();
        let outcome = scene.writer.apply(scene.pays(scene.gold(), 5, buyer.unit(), stranger)?).await?;
        support::say!("[connected_i2] a path to a unit never started: {outcome:?}");
        if orphans == 0 && matches!(outcome, Outcome::Refused(_)) { Ok(()) } else { Err(Failure::unequal("the orphan rows and the outcome of a path to a unit never started", &(0_usize, "Refused"), &(orphans, &outcome))) }
    })
}

#[test]
fn correct_i2_a_path_between_units_of_two_kinds_is_applied_and_a_leg_in_a_measure_its_kind_lacks_is_refused_jg1251_and_one_to_a_kind_that_holds_no_value_jg1236() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        ok(scene.writer.apply(scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?).await, "gold from a buyer to a drawer, two kinds")?;
        ok(scene.writer.apply(scene.pays(scene.gold(), 2, drawer.unit(), buyer.unit())?).await, "gold back")?;
        let (bought, drew) = (scene.balance(buyer.unit(), scene.gold()).await?, scene.balance(drawer.unit(), scene.gold()).await?);
        support::say!("[correct_i2] after the paths the buyer holds {bought} and the drawer {drew} in gold");
        if bought != -3 || drew != 3 {
            return Err(Failure::unequal("the gold of the buyer and of the drawer", &(-3_i64, 3_i64), &(bought, drew)));
        }
        denied(scene.writer.apply(scene.pays(scene.names.silver, 5, buyer.unit(), drawer.unit())?).await, &not_its_measure(), "silver to a drawer, whose kind declares gold only")?;
        denied(scene.writer.apply(scene.pays(scene.names.silver, 5, drawer.unit(), buyer.unit())?).await, &not_its_measure(), "silver from a drawer")?;
        denied(scene.writer.apply(scene.pays(scene.names.bronze, 5, buyer.unit(), drawer.unit())?).await, &not_its_measure(), "bronze, a measure no kind declares")?;
        // An agent declared to hold has no start (`an-agent-start-takes-no-value-sides`, a must-not-compile program): a path to the first
        // agent, whose kind holds no value, is refused by its sides, not by JG1236.
        let both = scene.world.command("two paths", vec![path(scene.gold(), 4, buyer.unit(), drawer.unit())?, path(scene.names.silver, 4, buyer.unit(), drawer.unit())?])?;
        denied(scene.writer.apply(both).await, &not_its_measure(), "one path good and one in a measure the drawer lacks: the act is refused whole")?;
        // The pure judge, with legs no path makes: each measure sums to zero on its own, whatever kinds hold it.
        let (gold, silver) = (id::issue(), id::issue());
        let kinds = wall(gold, silver)?;
        let (payer, till, vault, ledger) = (id::issue(), id::issue(), id::issue(), id::issue());
        let pins = (Under::of("buyer", 1)?, Under::of("drawer", 1)?, Under::of("vault", 1)?, Under::of("ledger", 1)?);
        let plan = || ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(payer, pins.0.clone()).unit(till, pins.1.clone()).unit(vault, pins.2.clone()).unit(ledger, pins.3.clone());
        for (what, got) in [
            ("a buyer to a drawer", kinds.judge(&plan().leg(payer, gold, -5).leg(till, gold, 5))),
            ("a buyer to a drawer and a vault, three kinds", kinds.judge(&plan().leg(payer, gold, -5).leg(till, gold, 3).leg(vault, gold, 2))),
            ("two measures each balanced", kinds.judge(&plan().leg(payer, gold, -5).leg(till, gold, 5).leg(payer, silver, -1).leg(payer, silver, 1))),
        ] {
            if got != Ok(()) {
                return Err(Failure::unequal("the judgement", "Ok", &got).within(what));
            }
        }
        for (what, got) in [
            ("a measure that sums to 4 of 5", kinds.judge(&plan().leg(payer, gold, -5).leg(till, gold, 4))),
            ("a lone leg", kinds.judge(&plan().leg(payer, gold, -5))),
            ("gold up 5 and silver down 5: the whole sums to zero, no measure does", kinds.judge(&plan().leg(payer, gold, 5).leg(payer, silver, -5))),
            ("a sum that overflows", kinds.judge(&plan().leg(payer, gold, i64::MAX).leg(till, gold, 1))),
        ] {
            if got != Err(unbalanced()) {
                return Err(Failure::unrefused(&unbalanced(), &got).within(what));
            }
        }
        let lacks = kinds.judge(&plan().leg(till, silver, -5).leg(payer, silver, 5));
        if lacks != Err(not_its_measure()) {
            return Err(Failure::unrefused(&not_its_measure(), &lacks).within("a leg in a measure the kind lacks"));
        }
        let held_none = kinds.judge(&plan().leg(payer, gold, -5).leg(ledger, gold, 5));
        if held_none != Err(no_value()) {
            return Err(Failure::unrefused(&no_value(), &held_none).within("a leg to a unit of a kind that holds no value"));
        }
        Ok(())
    })
}

#[test]
fn enforced_i2_every_shape_of_command_that_moves_value_meets_the_one_judge_the_per_kind_sum_is_gone_and_the_refusal_has_its_own_code() -> Result<(), Failure> {
    let kinds = split("src/kind_rules/kinds")?;
    let judge_source = split("src/kind_rules/judge")?;
    let writer = [split("src/writer")?, split("src/plan")?, source("src/acts.rs")?, split("src/kind_rules/act_plan")?].concat();
    let per_kind = [kinds.matches(".balanced(").count(), judge_source.matches(".balanced(").count(), writer.matches(".balanced(").count()];
    let legs_calls = judge_source.matches("self.legs(act)").count();
    support::say!("[enforced_i2] calls of the per-kind `.balanced(` in kinds.rs, judge.rs and the writer path: {per_kind:?}; calls of the judge's `legs(kinds, act)`: {legs_calls}; code {}", unbalanced().code());
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let other = scene.opened(&scene.buyer_one(Sensitivity::NotSensitive)?)?;
        // A start and a path in one command that calls no kind are a mixed act, applied whole (design.md 4.2).
        let fresh = other.unit();
        let plain = scene.world.command("starts a buyer and pays", vec![path(scene.gold(), 5, fresh, drawer.unit())?])?.starting(other);
        let _mixed = applied(scene.writer.apply(scene.world.delivered(plain)?).await, "a start and a path in one command that calls no operation kind")?;
        let done = applied(scene.writer.apply(scene.settles(SETTLE, 5, buyer.unit())?).await, "the operation `settle` starts a buyer and moves gold to it, balanced")?;
        let started = scene.started_by(done.transaction(), BUYER).await?;
        let (gained, lost) = (scene.balance(started, scene.gold()).await?, scene.balance(buyer.unit(), scene.gold()).await?);
        support::say!("[enforced_i2] the call handed in no start and no path: the writer started a buyer from the operation's step, which holds {gained} gold, and the handed buyer holds {lost}");
        if gained != 5 || lost != -5 {
            return Err(Failure::unequal("the gold of the unit the call started and of the unit handed in", &(5_i64, -5_i64), &(gained, lost)));
        }
        denied(scene.writer.apply(scene.settles(SETTLE_SILVER, 5, buyer.unit())?).await, &not_its_measure(), "the operation `settle` moves silver to the drawer it starts, a measure the drawer's kind lacks")?;
        denied(scene.writer.apply(scene.settles(SETTLE_BRONZE, 5, buyer.unit())?).await, &not_its_measure(), "the operation `settle`, bronze, a measure no kind declares")?;
        let with_fact = scene.world.command("pays and states", vec![path(scene.names.silver, 5, buyer.unit(), drawer.unit())?])?.changing(engine::command::Changing::new(drawer.unit()).stating(crate::scene::text(scene.names.label, "x")?));
        denied(scene.writer.apply(scene.world.delivered(with_fact)?).await, &not_its_measure(), "a path in a measure the drawer lacks and a fact change in one command that calls no operation kind")
    })?;
    if per_kind == [0, 0, 0] && legs_calls == 1 { Ok(()) } else { Err(Failure::unequal("the per-kind sums and the calls of the judge's legs", &([0_usize; 3], 1_usize), &(per_kind, legs_calls))) }
}

#[test]
fn enforced_i2_c_a_path_of_the_writer_runs_the_check_a_transaction_kind_owns_on_the_effects_of_an_act() -> Result<(), Failure> {
    run(async {
        // A path moves value: an act whose transaction kind allows facts alone is refused JG1231, beside a fact change of an
        // allowed effect applied.
        let (scene, buyer, drawer) = paying().await?;
        let _facts = scene.hold("facts only", Transaction::allowing(&[Effect::Fact], &[])?).await?;
        let allowed = scene.changing_label(buyer.unit(), "a label")?.transaction_under("facts only", 1)?;
        ok(scene.writer.apply(allowed).await, "a fact change under a kind whose effects allow it")?;
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        let path = scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?.transaction_under("facts only", 1)?;
        denied(scene.writer.apply(path).await, &Cause::Kind(Rule::Unit(unit::refusal::Refusal::EffectNotAllowed)), "a path whose value its transaction kind forbids")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        if before.holdings != after.holdings || before.paths != after.paths {
            return Err(Failure::unequal("the holdings and paths around a refused path", &before, &after));
        }
        Ok(())
    })
}

#[test]
fn atomic_i2_an_act_of_two_paths_whose_second_is_in_a_measure_its_kind_lacks_and_a_start_beside_a_refused_path_write_nothing() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let before = (crate::common::image(&scene.lane.walls, &scene.writer).await?, scene.held_starts().await?.len());
        let moves = vec![path(scene.gold(), 5, buyer.unit(), drawer.unit())?, path(scene.names.silver, 5, buyer.unit(), drawer.unit())?];
        denied(scene.writer.apply(scene.world.command("two paths", moves)?).await, &not_its_measure(), "the second path is in silver, which a drawer lacks")?;
        denied(scene.writer.apply(scene.settles(SETTLE_SILVER, 5, buyer.unit())?).await, &not_its_measure(), "a start beside a path the new unit's kind refuses, through the operation `settle`")?;
        let after = (crate::common::image(&scene.lane.walls, &scene.writer).await?, scene.held_starts().await?.len());
        support::say!("[atomic_i2] holding rows {} before and {} after; path rows {} and {}; start rows {} and {}", before.0.holdings.len(), after.0.holdings.len(), before.0.paths.len(), after.0.paths.len(), before.1, after.1);
        if before.0.holdings == after.0.holdings && before.0.paths == after.0.paths && before.0.units == after.0.units && before.1 == after.1 { Ok(()) } else { Err(Failure::unequal("the holdings, paths, units and start rows around the refused acts", &before, &after)) }
    })
}

#[test]
fn isolated_i2_each_wall_balances_a_measure_by_the_kinds_it_holds_and_a_path_in_the_others_measure_is_refused() -> Result<(), Failure> {
    run(async {
        let (gold_wall, silver_wall) = (Scene::new().await?, Scene::new().await?);
        let silver_only = |scene: &Scene| -> Result<Entity, Failure> {
            let both = record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed);
            Ok(Entity::new(scene.names.state, "open", Sensitivity::NotSensitive, Access::Open)?.valued(both).measuring(scene.names.silver)?)
        };
        for kind in [BUYER, DRAWER] {
            let _gold_kind = gold_wall.hold(kind, valued(&gold_wall.names, gold_wall.gold(), false, Sensitivity::NotSensitive)?).await?;
            let _silver_kind = silver_wall.hold(kind, silver_only(&silver_wall)?).await?;
        }
        let mut units = Vec::new();
        for scene in [&gold_wall, &silver_wall] {
            let (buyer, drawer) = (scene.opened(&scene.buyer_one(Sensitivity::NotSensitive)?)?, scene.opened(&scene.drawer_one(Sensitivity::NotSensitive)?)?);
            ok(scene.writer.apply(scene.starts(&buyer)?).await, "a buyer")?;
            ok(scene.writer.apply(scene.starts(&drawer)?).await, "a drawer")?;
            units.push((buyer.unit(), drawer.unit()));
        }
        let [(gb, gd), (sb, sd)] = [units.first().copied().ok_or_else(|| Failure::missing("gold units", &units))?, units.get(1).copied().ok_or_else(|| Failure::missing("silver units", &units))?];
        ok(gold_wall.writer.apply(gold_wall.pays(gold_wall.gold(), 5, gb, gd)?).await, "the gold wall, gold")?;
        denied(gold_wall.writer.apply(gold_wall.pays(gold_wall.names.silver, 5, gb, gd)?).await, &not_its_measure(), "the gold wall, silver")?;
        ok(silver_wall.writer.apply(silver_wall.pays(silver_wall.names.silver, 5, sb, sd)?).await, "the silver wall, silver")?;
        denied(silver_wall.writer.apply(silver_wall.pays(silver_wall.gold(), 5, sb, sd)?).await, &not_its_measure(), "the silver wall, gold")
    })
}

#[test]
fn concurrent_i2_balanced_and_unbalanced_paths_race_in_twenty_rounds_each_gets_one_outcome_and_each_measure_of_the_wall_sums_to_zero() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let scene = Arc::new(scene);
        let (buyer, drawer) = (buyer.unit(), drawer.unit());
        let (mut good, mut bad) = (0_usize, 0_usize);
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(4));
            let mut callers = Vec::new();
            for caller in 0..4_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let command = scene.pays(if caller < 2 { scene.gold() } else { scene.names.silver }, 1, buyer, drawer)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, Failure>((caller, scene.writer.apply(command).await))
                }));
            }
            for caller in callers {
                let (who, outcome) = caller.await??;
                match (who < 2, outcome) {
                    (true, Ok(Outcome::Applied(_))) => good = good.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (false, Ok(Outcome::Refused(done))) if done.cause() == not_its_measure() => bad = bad.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (false, Ok(Outcome::Repeated(done))) if done.cause() == not_its_measure() => bad = bad.checked_add(1).ok_or_else(|| Failure::overflow("a count"))?,
                    (_valid, other) => return Err(Failure::unequal("the outcome of a racing path", "gold applied, silver refused as not its measure", &other).within(&("round", round, "caller", who))),
                }
            }
        }
        let (gold_sum, silver) = (scene.held_in(scene.gold()).await?, scene.held_in(scene.names.silver).await?);
        let drawn = scene.balance(drawer, scene.gold()).await?;
        support::say!("[concurrent_i2] 20 rounds of 4 callers: {good} applied, {bad} refused with {}; the wall's gold sums to {gold_sum}, its silver to {silver}; the drawer holds {drawn} gold", not_its_measure().code());
        if good == 40 && bad == 40 && gold_sum == 0 && silver == 0 && drawn == 40 { Ok(()) } else { Err(Failure::unequal("the paths applied and refused, the wall's gold and silver, and the drawer's gold", &(40_usize, 40_usize, 0_i64, 0_i64, 40_i64), &(good, bad, gold_sum, silver, drawn))) }
    })
}

#[test]
fn audited_i2_a_refused_leg_names_its_agent_its_code_and_reason_and_an_applied_path_names_its_units_and_its_transaction() -> Result<(), Failure> {
    run(async {
        let (scene, buyer, drawer) = paying().await?;
        let done = refused(scene.writer.apply(scene.pays(scene.names.silver, 5, buyer.unit(), drawer.unit())?).await, &not_its_measure(), "a path in a measure the drawer lacks")?;
        let good = applied(scene.writer.apply(scene.pays(scene.gold(), 5, buyer.unit(), drawer.unit())?).await, "a good path")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or_else(|| Failure::missing("transaction row of the refusal", &(done.transaction(), &headers)))?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        support::say!("[audited_i2] the refusal is a transaction row with its reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|cause| cause.code()));
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the act names", &(trigger, &held)))?;
            if named.agent() != scene.world.agent {
                return Err(Failure::unequal("the agent an act names, the one that proved it", &scene.world.agent, &named.agent()));
            }
        }
        let paths: Vec<transaction::path::Row<'_, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::path::Column::Table).await?;
        let named = paths.iter().any(|row| row.transaction() == good.transaction() && row.path().from() == buyer.unit() && row.path().to() == drawer.unit());
        let refused_paths = paths.iter().filter(|row| row.transaction() == done.transaction()).count();
        support::say!("[audited_i2] the applied path row names its two units and its transaction: {named}; the refused act wrote {refused_paths} path rows");
        if recorded == Some(not_its_measure()) && named && refused_paths == 0 { Ok(()) } else { Err(Failure::unequal("the recorded cause, whether the applied path names its units, and the paths the refused act wrote", &(Some(not_its_measure()), true, 0_usize), &(&recorded, named, refused_paths))) }
    })
}

#[test]
fn load_i2_four_thousand_paths_between_two_kinds_by_eight_callers_each_judged_per_measure() -> Result<(), Failure> {
    run(async {
        const ACTS: usize = 4_000;
        let (scene, buyer, drawer) = paying().await?;
        let scene = Arc::new(scene);
        let (buyer, drawer) = (buyer.unit(), drawer.unit());
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let command = scene.pays(scene.gold(), 1, buyer, drawer)?;
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "a path")?;
                    times.push(at.elapsed().as_micros());
                    each = each.checked_add(8).ok_or_else(|| Failure::overflow("a count"))?;
                }
                Ok::<_, Failure>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await??);
        }
        let ms = began.elapsed().as_millis();
        let (rate, slowest) = (per_second(ACTS, ms)?, p99(&mut times)?);
        support::say!("[load_i2] {ACTS} paths of gold from a buyer to a drawer, by 8 callers: {ms} ms, {rate} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", slowest / 1000);
        meets_floor("load_i2", rate, slowest)?;
        let held = scene.balance(drawer, scene.gold()).await?;
        support::say!("[load_i2] the drawer holds {held} gold; local figures only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i2_a_fact_a_value_holding_kind_marks_sensitive_is_stored_as_ciphertext_and_not_as_the_plain_text() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        scene.valued_kinds(Sensitivity::Sensitive).await?;
        let secret = "secret name";
        let buyer = scene.opened(&scene.buyer_one(Sensitivity::Sensitive)?)?.stating(crate::scene::text(scene.names.label, secret)?);
        ok(scene.writer.apply(scene.starts(&buyer)?).await, "a buyer states a sensitive fact")?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let plain = facts.iter().any(|row| row.unit() == buyer.unit() && row.attribute() == scene.names.label && row.value().encode() == secret.as_bytes());
        support::say!("[private_i2] the sensitive fact of a unit that holds value is stored as the plain text: {plain}");
        if plain { Err(Failure::unequal("whether a fact a value-holding kind marks Sensitive is stored as plain text, where design.md section 10 asks ciphertext", &false, &plain)) } else { Ok(()) }
    })
}
