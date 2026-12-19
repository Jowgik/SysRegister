//! Item 2: every unit has a kind; a start with none does not compile, and none reaches the store (design.md section 4: "every unit has
//! a kind"; founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind").

use unit::records::Stateful;
use crate::common::{applied, denied, ok, refused, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{LISTING, Scene, listing, text};
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use record::fact::FactRow;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Barrier;
use fixture::carry::Project;

#[test]
fn immutable_i2_a_start_row_whose_kind_was_changed_around_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let start = scene.listed(5, 10)?;
        let done = applied(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        if scene.findings(&scene.writer).await? != 0 {
            return Err(String::from("a clean wall was given findings"));
        }
        let commit = scene.commit_of(&scene.writer, done.transaction()).await?;
        let touched = scene.forge_kind(start.unit()).await?;
        let found = scene.report(&scene.writer).await?;
        let want = [Finding::RowChanged { commit, table: SealTable::UnitVersions }, Finding::RowChanged { commit, table: SealTable::Units }];
        println!("[immutable_i2] kind of one start row changed around the engine: {touched} row, findings {:?}", found.findings());
        if touched == 1 && found.findings() == want { Ok(()) } else { Err(format!("rows touched {touched}, findings {:?}, want {want:?}", found.findings())) }
    })
}

#[test]
fn deterministic_i2_starts_under_two_versions_replay_to_the_same_rows_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let (shelf, first) = unit::shelf::Shelf::<unit::records::Entity>::of(scene.pwriter.wall()).declared(LISTING, listing(&scene.names)?).map_err(shown)?;
        let wider = unit::records::Entity::new(scene.names.state, "open", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|entity| entity.then("open", "sold"))
            .and_then(|entity| entity.then("sold", "shipped"))
            .and_then(|entity| entity.with(scene.names.price, unit::records::Sensitivity::NotSensitive))
            .and_then(|entity| entity.with(scene.names.asking, unit::records::Sensitivity::NotSensitive))
            .map_err(shown)?;
        let second = shelf.declared(LISTING, wider).map_err(shown)?.1;
        scene.declare(&first).await?;
        scene.declare(&second).await?;
        let (one, two) = (scene.listed(5, 10)?, crate::scene::started(&second)?.stating(text(scene.names.state, "open")?));
        let list = vec![
            scene.setup()?.into(),
            scene.moving(&first)?,
            scene.starts(&one)?,
            scene.moving(&second)?,
            scene.starts(&two)?,
            scene.stepping(one.unit(), "sold")?,
            scene.stepping(two.unit(), "sold")?,
            scene.stepping(two.unit(), "shipped")?,
        ];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        println!("[deterministic_i2] replayed {ran} acts, {applied} applied, 0 differences");
        if ran != applied {
            return Err(format!("{applied} of {ran} acts applied"));
        }
        let other = Scene::bare().await?;
        let version = other.version_of(LISTING, listing(&other.names)?)?;
        other.declare(&version).await?;
        let list = vec![other.setup()?.into(), other.moving(&version)?, other.starts(&other.listed(5, 10)?)?];
        swapped_differs(&other, &list, 1, 2).await
    })
}

#[test]
fn ssot_i2_a_units_kind_is_held_once_in_its_start_row_and_stated_as_no_fact() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let start = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        let held = scene.held_starts().await?.iter().find(|row| row.unit() == start.unit()).map(|row| (row.under().name().to_owned(), row.under().version()));
        let facts: Vec<FactRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let stated: BTreeSet<_> = facts.iter().filter(|row| row.unit() == start.unit()).map(FactRow::attribute).collect();
        let want = BTreeSet::from([scene.names.state, scene.names.price, scene.names.asking]);
        println!("[ssot_i2] start row {held:?}; the unit's facts name {} attributes", stated.len());
        if held == Some((String::from(LISTING), 1)) && stated == want { Ok(()) } else { Err(format!("the start row holds {held:?}; the unit states {stated:?}")) }
    })
}

#[test]
fn connected_i2_every_start_row_of_a_wall_names_a_kind_the_wall_holds() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        for starting in [scene.listed(5, 10)?, crate::scene::started(&scene.account_one()?)?.stating(text(scene.names.state, "active")?)] {
            ok(scene.writer.apply(scene.starts(&starting)?).await, "a unit starts")?;
        }
        let held: BTreeSet<String> = scene.carried_by(&scene.writer).await?.iter().map(|each| each.row(base::id::Uuid::nil(), base::id::Uuid::nil()).name().to_owned()).collect();
        let starts = scene.held_starts().await?;
        let unnamed: Vec<_> = starts.iter().filter(|row| !held.contains(row.under().name())).map(|row| row.under().name().to_owned()).collect();
        println!("[connected_i2] {} start rows, kinds held {held:?}, rows naming a kind the wall does not hold: {unnamed:?}", starts.len());
        if unnamed.is_empty() && !starts.is_empty() { Ok(()) } else { Err(format!("start rows name {unnamed:?}")) }
    })
}

#[test]
fn correct_i2_a_start_names_a_kind_and_a_version_in_force_and_none_of_no_kind_reaches_the_store() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        ok(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "a start under the kind and version in force")?;
        let no_kind = scene.unheld()?.stating(text(scene.names.state, "open")?);
        denied(scene.writer.apply(scene.starts(&no_kind)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a kind the wall never took")?;
        let above = scene.above()?.stating(text(scene.names.state, "open")?);
        denied(scene.writer.apply(scene.starts(&above)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a version above the one in force")?;
        // A start under version 0 has no maker: no shelf declares a version 0 and `Version::stored` is closed
        // (`a-version-is-not-read-back-by-the-closed-stored`, a must-not-compile program).
        if record::start::Under::of("a\0b", 1).is_ok() {
            return Err(String::from("a kind name no text column holds was made"));
        }
        // A node begun with no kind does not compile: programs/a-node-is-begun-with-its-kind.rs, compile_proof_i2 (founder-rulings.md,
        // 2026-11-19: "yes. do them all and run the tests").
        Ok(())
    })
}

#[test]
fn enforced_i2_a_start_of_a_kind_the_wall_does_not_hold_is_refused_with_its_code_and_writes_no_unit() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let before = scene.held_starts().await?.len();
        let wrong = scene.unheld()?.stating(text(scene.names.state, "open")?);
        let done = refused(scene.writer.apply(scene.starts(&wrong)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "a kind the wall never took")?;
        let after = scene.held_starts().await?.len();
        println!("[enforced_i2] refused with {}; start rows before {before}, after {after}", done.cause().code());
        if after == before { Ok(()) } else { Err(format!("{} start rows were written by a refused start", after.saturating_sub(before))) }
    })
}

#[test]
fn atomic_i2_an_act_of_two_starts_whose_second_has_no_kind_in_force_writes_neither() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let before = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len());
        let command = scene.world.command("starts two units", Vec::new())?.starting(scene.listed(5, 10)?).starting(scene.unheld()?.stating(text(scene.names.state, "open")?));
        denied(scene.writer.apply(command).await, Cause::Kind(Rule::UnitOfNoKindInForce), "the second start has no kind in force")?;
        let after = (scene.held_starts().await?.len(), scene.fact_rows(&scene.writer).await?.len());
        println!("[atomic_i2] start rows and action fact rows before {before:?}, after {after:?}");
        if before == after { Ok(()) } else { Err(String::from("a refused act left a row")) }
    })
}

#[test]
fn isolated_i2_the_starts_of_one_wall_are_read_by_no_other_and_a_wall_starts_under_its_own_kinds_only() -> Result<(), String> {
    run(async {
        let (one, two) = (Scene::new().await?, Scene::new().await?);
        let _held = one.five().await?;
        let start = one.listed(5, 10)?;
        ok(one.writer.apply(one.starts(&start)?).await, "the first wall starts a listing")?;
        let seen: Vec<_> = two.held_starts().await?.iter().filter(|row| row.unit() == start.unit()).map(record::start::Start::unit).collect();
        denied(two.writer.apply(two.starts(&two.listed(5, 10)?)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "the second wall took no listing kind")?;
        if seen.is_empty() { Ok(()) } else { Err(String::from("another wall reads the unit")) }
    })
}

#[test]
fn concurrent_i2_four_valid_starts_and_one_without_a_kind_race_in_twenty_rounds_each_get_their_own_outcome() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let _five = scene.five().await?;
        let mut applied = 0_usize;
        let mut denied_count = 0_usize;
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(5));
            let mut callers = Vec::new();
            for caller in 0..5_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let starting = if caller == 4 { scene.unheld()?.stating(text(scene.names.state, "open")?) } else { scene.listed(5, 10)? };
                    let command = scene.starts(&starting)?;
                    let _wait = barrier.wait().await;
                    Ok::<_, String>((caller, scene.writer.apply(command).await))
                }));
            }
            for caller in callers {
                let (who, outcome) = caller.await.map_err(shown)??;
                match (who, outcome) {
                    (4, Ok(Outcome::Refused(done))) if done.cause() == Cause::Kind(Rule::UnitOfNoKindInForce) => denied_count = denied_count.saturating_add(1),
                    (4, Ok(Outcome::Repeated(done))) if done.cause() == Cause::Kind(Rule::UnitOfNoKindInForce) => denied_count = denied_count.saturating_add(1),
                    (4, other) => return Err(format!("round {round}: the start of no kind got {other:?}")),
                    (_valid, Ok(Outcome::Applied(_))) => applied = applied.saturating_add(1),
                    (_valid, other) => return Err(format!("round {round}: a valid start got {other:?}")),
                }
            }
        }
        let units = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).count();
        println!("[concurrent_i2] 20 rounds of 5 callers: {applied} applied, {denied_count} refused with JG1253, {units} listing start rows");
        if applied == 80 && denied_count == 20 && units == 80 { Ok(()) } else { Err(format!("{applied} applied, {denied_count} refused, {units} rows")) }
    })
}

#[test]
fn audited_i2_a_refused_start_names_its_agent_and_its_code() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let wrong = scene.unheld()?.stating(text(scene.names.state, "open")?);
        let done = refused(scene.writer.apply(scene.starts(&wrong)?).await, Cause::Kind(Rule::UnitOfNoKindInForce), "no kind in force")?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| String::from("the refusal names no trigger"))?;
        if named.agent() == scene.world.agent { Ok(()) } else { Err(String::from("the refusal names another agent than the one that proved it")) }
    })
}

#[test]
fn load_i2_twenty_thousand_units_started_under_a_kind_by_eight_callers() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let _five = scene.five().await?;
        const PER_ACT: usize = 166;
        const UNITS: usize = 20_000;
        let acts = UNITS.div_ceil(PER_ACT);
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < acts {
                    let here = PER_ACT.min(UNITS.saturating_sub(each.saturating_mul(PER_ACT)));
                    let mut command = scene.world.command("starts units", Vec::new())?;
                    for _unit in 0..here {
                        command = command.starting(scene.listed(5, 10)?);
                    }
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "an act of starts")?;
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
        let p99 = crate::scene::p99(&mut times)?;
        let per_second = crate::scene::per_second(UNITS, ms)?;
        println!("[load_i2] {UNITS} units in {acts} acts by 8 callers: {ms} ms, {per_second} units a second, p99 of an act of {PER_ACT} units {} ms", p99 / 1000);
        let rows = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).count();
        println!("[load_i2] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job; {rows} listing start rows");
        if rows == UNITS { Ok(()) } else { Err(format!("{rows} start rows of {UNITS}")) }
    })
}

#[test]
fn private_i2_a_unit_of_a_kind_that_marks_a_fact_sensitive_stores_that_fact_as_ciphertext() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let stored = crate::scene::sensitive_as_stored(&scene).await?;
        println!("[private_i2] a fact its kind marks Sensitive is stored as the plain text: {}", stored == b"secret name");
        if stored == b"secret name" { Err(String::from("a unit's fact its kind marks Sensitive is stored as plain text: no ciphertext (design.md section 10: erasure is built after the kinds)")) } else { Ok(()) }
    })
}
