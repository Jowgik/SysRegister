//! Item 3: a time guard holds before the timed act runs (founder-rulings.md#time, 2026-11-17: "1. yes" to "Must state rules that depend
//! on a time also hold before the timed act runs?"; design.md 4.3, "A time fact compared with the act's time"; design.md section 6,
//! step 5). An operation kind declares time guards (`Operation::timed`), and an entity kind declares rules that read the act's time;
//! the writer judges both against the act's own time, the database's, before one row of the act is written.

use crate::common::{applied, denied, ok, refused, rows, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order_after, swapped_differs};
use crate::scene::{AUCTION, BID, BID_AT, BID_TWO, HOUR, PERIOD, Scene, WINDOW, WINDOW_PERIOD, auction, guarded, guarded_over, now, p99, per_second, period_with_label, text, time, window, window_over};
use base::id::Uuid;
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::Clock;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::Operator;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Barrier;
use unit::access::Access;
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;
use fixture::carry::Project;

fn late() -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)))
}

fn late_at() -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(OperatorRefusal::MustBeLessOrEqual)))
}

/// The source text of a file of the engine crate.
fn source(path: &str) -> Result<String, String> {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).map_err(shown)
}

/// The source text of a file of the engine crate that is split by duty: the index, then every file of the folder of its name
/// and of the folders in it.
fn split(path: &str) -> Result<String, String> {
    let mut text = source(&format!("{path}.rs"))?;
    let mut folders = vec![std::path::PathBuf::from(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).map_err(shown)? {
            let found = entry.map_err(shown)?.path();
            if found.is_dir() {
                folders.push(found);
            } else {
                text.push_str(&std::fs::read_to_string(found).map_err(shown)?);
            }
        }
    }
    Ok(text)
}

/// A scene whose wall holds the auction kind, the two bid kinds that read the auction's end, and the window kind.
async fn bidding(mark: Sensitivity) -> Result<Scene, String> {
    let scene = Scene::new().await?;
    let _auction = scene.hold(AUCTION, auction(&scene.names, mark, false, Access::Closed)?).await?;
    let before_end = crate::scene::Scene::before_the_end(scene.names.ends, Operator::LessThan)?;
    let at_end = crate::scene::Scene::before_the_end(scene.names.ends, Operator::LessThanOrEqual)?;
    let _bid = scene.hold(BID, guarded(&scene.names, before_end)?).await?;
    let _bid_at = scene.hold(BID_AT, guarded(&scene.names, at_end)?).await?;
    let both = crate::scene::Scene::before_the_end(scene.names.ends, Operator::LessThan)?;
    let _bid_two = scene.hold(BID_TWO, guarded_over(&scene.names, AUCTION, 2, both)?).await?;
    let _window = scene.hold(WINDOW, window(&scene.names, 4_102_444_800_000_000)?).await?;
    Ok(scene)
}

#[test]
fn immutable_i3_a_call_refused_by_its_guard_leaves_the_record_as_it_was_and_a_guard_changed_around_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let soon = now()?.saturating_add(HOUR);
        ok(scene.writer.apply(scene.bids(BID, &[soon])?).await, "a bid before the auction's end")?;
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.bids(BID, &[now()?.saturating_sub(HOUR)])?).await, late(), "a bid after the auction's end")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        if before.units != after.units || before.versions != after.versions || before.facts != after.facts || scene.findings(&scene.writer).await? != 0 {
            return Err(String::from("a refused bid changed a unit, a version or a fact, or the seal found something"));
        }
        let body = support::project::carried_attributes()?[5];
        let touched = scene.forge_act_fact(&scene.writer, body).await?;
        let report = scene.report(&scene.writer).await?;
        // The acts whose action carried the version's body state it in their action facts; changing it changes the action fact
        // table and the action row whose leaf covers it, at each of their commits.
        let mut want = Vec::new();
        for commit in [1_i64, 3, 4, 5, 6, 7] {
            want.push(Finding::RowChanged { commit, table: SealTable::ActionFacts });
            want.push(Finding::RowChanged { commit, table: SealTable::Actions });
        }
        println!("[immutable_i3] the kind bodies (the guards) changed around the engine: {touched} rows, findings {:?}", report.findings());
        if touched > 0 && report.findings() == want.as_slice() { Ok(()) } else { Err(format!("rows {touched}, findings {:?}, want {want:?}", report.findings())) }
    })
}

#[test]
fn deterministic_i3_a_replay_judges_a_guard_by_the_recorded_time_and_not_the_replayers_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let (kind, held) = (scene.version_of(AUCTION, auction(&scene.names, Sensitivity::NotSensitive, false, Access::Closed)?)?, scene.version_of(BID, guarded(&scene.names, Scene::before_the_end(scene.names.ends, Operator::LessThan)?)?)?);
        scene.declare(&kind).await?;
        scene.declare(&held).await?;
        let soon = now()?.saturating_add(4_000_000);
        let list = vec![scene.setup()?.into(), scene.moving(&kind)?, scene.moving(&held)?, scene.bids(BID, &[soon])?, scene.bids(BID, &[soon])?];
        let (ran, applied) = same_in_order_after(&scene, &list, std::time::Duration::from_secs(6)).await?;
        if applied != ran {
            return Err(format!("{applied} of {ran} acts applied; each was a bid before its auction's end and applies again at its recorded time"));
        }
        let first = ran;
        println!("[deterministic_i3] the bids were applied before the auction's end; the replay ran {first} acts after it, at the recorded times, with 0 differences in outcomes and rows");
        let other = Scene::bare().await?;
        let (kind, held) = (other.version_of(AUCTION, auction(&other.names, Sensitivity::NotSensitive, false, Access::Closed)?)?, other.version_of(BID, guarded(&other.names, Scene::before_the_end(other.names.ends, Operator::LessThan)?)?)?);
        other.declare(&kind).await?;
        other.declare(&held).await?;
        let swapped = vec![other.setup()?.into(), other.moving(&kind)?, other.moving(&held)?, other.bids(BID, &[now()?.saturating_add(HOUR)])?];
        swapped_differs(&other, &swapped, 2, 3).await
    })
}

#[test]
fn deterministic_i3_b_a_stored_guarded_call_reads_back_as_the_command_that_ran_with_the_same_hash() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let command = scene.bids(BID, &[now()?.saturating_sub(HOUR)])?;
        let ran = command.hash().map_err(shown)?;
        let done = refused(scene.writer.apply(command).await, late(), "a bid after the auction's end")?;
        let stored: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let row = stored.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| String::from("the refused call has no stored command"))?;
        let again = row.command().map_err(shown)?.hash().map_err(shown)?;
        println!("[deterministic_i3_b] the hash of the guarded call that ran and of the stored command read back are the same: {}", ran == again);
        if ran == again { Ok(()) } else { Err(String::from("the stored command of a guarded call reads back with another hash than the command that ran: a re-run from the store does not call the operation, so its guard is not judged")) }
    })
}

#[test]
fn ssot_i3_the_time_a_guard_reads_is_the_transactions_own_recorded_time_and_a_guard_that_reads_a_time_below_or_at_it_differs_by_its_operator() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let (kind, strict, loose) = (
            scene.version_of(AUCTION, auction(&scene.names, Sensitivity::NotSensitive, false, Access::Closed)?)?,
            scene.version_of(BID, guarded(&scene.names, Scene::before_the_end(scene.names.ends, Operator::LessThan)?)?)?,
            scene.version_of(BID_AT, guarded(&scene.names, Scene::before_the_end(scene.names.ends, Operator::LessThanOrEqual)?)?)?,
        );
        scene.declare(&kind).await?;
        scene.declare(&strict).await?;
        scene.declare(&loose).await?;
        let far = now()?.saturating_add(HOUR);
        let list = vec![scene.setup()?.into(), scene.moving(&kind)?, scene.moving(&strict)?, scene.moving(&loose)?, scene.bids(BID, &[far])?, scene.bids(BID_AT, &[far])?];
        let mut outcomes = vec![scene.world.founded()?];
        for command in &list {
            outcomes.push(scene.writer.apply(command.clone()).await.map_err(shown)?);
        }
        let (strict_at, loose_at) = (applied_time(outcomes.get(5), "the first bid")?, applied_time(outcomes.get(6), "the second bid")?);
        // A second wall, replayed at those very times: the guard compares the act's time with an end equal to it.
        let by = crate::common::recorded(&scene.lane.walls, &scene.writer).await?;
        let second = scene.lane.sharing().await?;
        let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut checked = 0_usize;
        for command in list.iter().take(4) {
            ok(again.apply(command.clone()).await, "a declaration or a move of the replay")?;
            checked = checked.saturating_add(1);
        }
        let at_strict = scene.bids(BID, &[strict_at])?;
        let at_loose = scene.bids(BID_AT, &[loose_at])?;
        let refused_at = refused(again.apply(at_strict).await, late(), "the strict guard, an end equal to the act's recorded time")?;
        let applied_at = applied(again.apply(at_loose).await, "the loose guard, an end equal to the act's recorded time")?;
        println!("[ssot_i3] replayed at the recorded times {strict_at} and {loose_at}: the guard `<` refused an end equal to the act's time (recorded time {}); the guard `<=` applied it (recorded time {})", refused_at.time(), applied_at.time());
        if refused_at.time() == strict_at && applied_at.time() == loose_at && checked == 4 { Ok(()) } else { Err(format!("the replayed acts' times {} and {} are not the recorded {strict_at} and {loose_at}", refused_at.time(), applied_at.time())) }
    })
}

/// The time of an applied outcome.
fn applied_time(got: Option<&Outcome>, what: &str) -> Result<i64, String> {
    if let Some(Outcome::Applied(done)) = got { Ok(done.time()) } else { Err(format!("{what}: want Applied, got {got:?}")) }
}

#[test]
fn connected_i3_a_guard_reads_the_facts_of_every_unit_the_act_touches_and_one_unit_past_its_end_refuses_the_whole_act() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        let before = scene.held_starts().await?.len();
        denied(scene.writer.apply(scene.bids(BID_TWO, &[soon, gone])?).await, late(), "two auctions, the second past its end")?;
        denied(scene.writer.apply(scene.bids(BID_TWO, &[gone, soon])?).await, late(), "two auctions, the first past its end")?;
        let middle = scene.held_starts().await?.len();
        ok(scene.writer.apply(scene.bids(BID_TWO, &[soon, soon])?).await, "two auctions, both before their end")?;
        let after = scene.held_starts().await?.len();
        println!("[connected_i3] start rows before {before}, after the two refused acts {middle}, after the applied act {after}");
        if before == middle && after == middle.saturating_add(2) { Ok(()) } else { Err(String::from("a guard did not judge every unit the act touches")) }
    })
}

#[test]
fn correct_i3_a_call_before_its_guards_time_is_applied_and_one_after_it_is_refused_jg1302_and_a_state_rule_that_reads_the_act_time_holds_the_same_way() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        ok(scene.writer.apply(scene.bids(BID, &[soon])?).await, "a bid before the auction's end")?;
        denied(scene.writer.apply(scene.bids(BID, &[gone])?).await, late(), "a bid after the auction's end")?;
        ok(scene.writer.apply(scene.bids(BID_AT, &[soon])?).await, "a bid before the end, the loose guard")?;
        denied(scene.writer.apply(scene.bids(BID_AT, &[gone])?).await, late_at(), "a bid after the end, the loose guard")?;
        ok(scene.writer.apply(scene.bids(WINDOW, &[soon])?).await, "a call before a guard whose time is a constant")?;
        let _early = scene.hold("early", crate::scene::window(&scene.names, 86_400_000_000)?).await?;
        denied(scene.writer.apply(scene.bids("early", &[soon])?).await, late(), "a call after a guard whose time is a constant, a day after the epoch")?;
        let done = applied(scene.writer.apply(scene.bids(BID, &[soon])?).await, "a bid whose end is handed in as its argument")?;
        let unit = scene.started_by(done.transaction(), AUCTION).await?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let wanted = base::fact::FactValue::time(soon).map_err(shown)?.encode();
        if !facts.iter().any(|row| row.unit() == unit && row.attribute() == scene.names.ends && row.value().encode() == wanted) {
            return Err(String::from("the writer did not state the argument `ends 1` as the end of the unit the call started"));
        }
        // A state rule: the entity kind's own rule holds the act's time below its end, for a start and for a change.
        let period = scene.hold(PERIOD, auction(&scene.names, Sensitivity::NotSensitive, true, Access::Open)?).await?;
        let start = |at: i64| -> Result<engine::command::Command, String> { scene.starts(&crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, at)?)) };
        ok(scene.writer.apply(start(soon)?).await, "a start before the period's end")?;
        denied(scene.writer.apply(start(gone)?).await, late(), "a start after the period's end")?;
        let kept = crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, soon)?);
        ok(scene.writer.apply(scene.starts(&kept)?).await, "a period that has not ended")?;
        let moved = scene.world.command("moves the end back", Vec::new())?.changing(engine::command::Changing::new(kept.unit()).stating(time(scene.names.ends, gone)?));
        denied(scene.writer.apply(moved).await, late(), "a change that leaves the period ended before the act")
    })
}

#[test]
fn correct_i3_b_a_change_after_the_end_is_refused_while_the_unit_is_still_open_and_no_act_has_closed_it() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let period = scene.hold(PERIOD, period_with_label(&scene.names)?).await?;
        let ends = now()?.saturating_add(3_000_000);
        let kept = crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, ends)?);
        ok(scene.writer.apply(scene.starts(&kept)?).await, "a unit that ends in three seconds")?;
        ok(scene.writer.apply(scene.changing_label(kept.unit(), "before the end")?).await, "a change before the end")?;
        tokio::time::sleep(std::time::Duration::from_secs(4)).await;
        denied(scene.writer.apply(scene.changing_label(kept.unit(), "after the end")?).await, late(), "a change after the end, though no act has closed the unit")?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let states = facts.iter().filter(|row| row.unit() == kept.unit() && row.attribute() == scene.names.state).count();
        println!("[correct_i3_b] the unit's state was stated {states} time (open, at its start): no act closed it, and the change four seconds after its end was refused by the rule that reads the act's time");
        if states == 1 { Ok(()) } else { Err(format!("the unit's state was stated {states} times: an act closed it")) }
    })
}

#[test]
fn enforced_i3_a_guard_is_judged_once_for_every_call_through_the_one_door_and_a_state_rule_that_reads_the_act_time_holds_on_every_door_of_the_unit() -> Result<(), String> {
    let kinds = split("src/kind_rules/kinds")?;
    let judge = [split("src/kind_rules/judge")?, split("src/kind_rules/act_plan")?, split("src/writer")?, split("src/plan")?, source("src/acts.rs")?].concat();
    let in_door = kinds.matches(".guarded(").count();
    let outside = judge.matches(".guarded(").count();
    println!("[enforced_i3] `.guarded(` called {in_door} time in the door (Held::checks) and {outside} times in the judge, the plan and the writer; code {}", late().code());
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let period = scene.hold(PERIOD, auction(&scene.names, Sensitivity::NotSensitive, true, Access::Open)?).await?;
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        // Every door of a unit of the period kind: a direct start, a call that starts it, and a change of its fact.
        denied(scene.writer.apply(scene.starts(&crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, gone)?))?).await, late(), "a direct start after the end")?;
        let kept = crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, soon)?);
        ok(scene.writer.apply(scene.starts(&kept)?).await, "a direct start before the end")?;
        let moved = scene.world.command("moves the end back", Vec::new())?.changing(engine::command::Changing::new(kept.unit()).stating(time(scene.names.ends, gone)?));
        denied(scene.writer.apply(moved).await, late(), "a change after the end")?;
        let _window_period = scene.hold(WINDOW_PERIOD, window_over(&scene.names, PERIOD, 4_102_444_800_000_000)?).await?;
        let through_a_call = scene.bids(WINDOW_PERIOD, &[gone])?;
        denied(scene.writer.apply(through_a_call).await, late(), "a call that starts a unit of the period kind after its end")
    })?;
    if in_door == 2 && outside == 0 { Ok(()) } else { Err(format!("`.guarded(` {in_door} in the door, {outside} elsewhere")) }
}

#[test]
fn enforced_i3_b_an_operations_guard_is_not_dodged_by_starting_the_same_unit_by_the_primitive_start_without_calling_the_operation() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let gone = now()?.saturating_sub(HOUR);
        let direct = scene.starts(&crate::scene::started(&scene.auction_one()?)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, gone)?))?;
        let outcome = scene.writer.apply(direct).await.map_err(shown)?;
        println!("[enforced_i3_b] a unit of the auction kind started directly, its end an hour past, the operation `bid` not called: {outcome:?}");
        if matches!(outcome, Outcome::Refused(_)) {
            Ok(())
        } else {
            Err(format!("the guard of the operation `bid` is dodged by the primitive Start: {outcome:?} (design.md 4.4: a closed block refuses a direct call; no block is built, and the entity kind `auction` carries no rule of its own)"))
        }
    })
}

#[test]
fn atomic_i3_an_act_of_two_starts_whose_second_is_past_its_end_and_a_refused_change_write_none_of_their_rows() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let period = scene.hold(PERIOD, auction(&scene.names, Sensitivity::NotSensitive, true, Access::Open)?).await?;
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        let before = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        denied(scene.writer.apply(scene.bids(BID_TWO, &[soon, gone])?).await, late(), "two starts, the second past its end")?;
        let two = scene.world.command("starts two", Vec::new())?.starting(crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, soon)?)).starting(crate::scene::started(&period)?.stating(text(scene.names.state, "open")?).stating(time(scene.names.ends, gone)?));
        denied(scene.writer.apply(two).await, late(), "two starts of the period kind, the second past its end")?;
        let after = crate::common::image(&scene.lane.walls, &scene.writer).await?;
        println!("[atomic_i3] unit rows {} before and {} after; version rows {} and {}; fact rows {} and {}", before.units.len(), after.units.len(), before.versions.len(), after.versions.len(), before.facts.len(), after.facts.len());
        if before.units == after.units && before.versions == after.versions && before.facts == after.facts { Ok(()) } else { Err(String::from("a refused act left a unit, a version or a fact")) }
    })
}

#[test]
fn isolated_i3_each_wall_judges_a_guard_by_the_version_of_the_kind_it_holds_and_the_act_time_of_its_own_writer() -> Result<(), String> {
    run(async {
        let (strict, lax) = (Scene::new().await?, Scene::new().await?);
        for scene in [&strict, &lax] {
            let _auction = scene.hold(AUCTION, auction(&scene.names, Sensitivity::NotSensitive, false, Access::Closed)?).await?;
        }
        let _strict = strict.hold(BID, guarded(&strict.names, Scene::before_the_end(strict.names.ends, Operator::LessThan)?)?).await?;
        let _lax = lax.hold(BID, window(&lax.names, 4_102_444_800_000_000)?).await?;
        let gone = now()?.saturating_sub(HOUR);
        denied(strict.writer.apply(strict.bids(BID, &[gone])?).await, late(), "the wall whose guard reads the auction's end")?;
        ok(lax.writer.apply(lax.bids(BID, &[gone])?).await, "the wall whose guard is a far constant, the same call")
    })
}

#[test]
fn concurrent_i3_valid_and_late_calls_race_in_twenty_rounds_each_gets_one_outcome_and_a_late_call_writes_no_unit() -> Result<(), String> {
    run(async {
        let scene = Arc::new(bidding(Sensitivity::NotSensitive).await?);
        let (mut good, mut bad) = (0_usize, 0_usize);
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        for round in 0..20_usize {
            let barrier = Arc::new(Barrier::new(4));
            let mut callers = Vec::new();
            for caller in 0..4_usize {
                let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
                callers.push(tokio::spawn(async move {
                    let command = scene.bids(BID, &[if caller < 2 { soon } else { gone }])?;
                    let _wait = barrier.wait().await;
                    Ok::<_, String>((caller, scene.writer.apply(command).await))
                }));
            }
            for caller in callers {
                let (who, outcome) = caller.await.map_err(shown)??;
                match (who < 2, outcome) {
                    (true, Ok(Outcome::Applied(_))) => good = good.saturating_add(1),
                    (false, Ok(Outcome::Refused(done))) if done.cause() == late() => bad = bad.saturating_add(1),
                    (false, Ok(Outcome::Repeated(done))) if done.cause() == late() => bad = bad.saturating_add(1),
                    (_valid, other) => return Err(format!("round {round}: caller {who} got {other:?}")),
                }
            }
        }
        let units = scene.held_starts().await?.iter().filter(|row| row.under().name() == AUCTION).count();
        println!("[concurrent_i3] 20 rounds of 4 callers: {good} applied, {bad} refused with {}, {units} auction start rows", late().code());
        if good == 40 && bad == 40 && units == 40 { Ok(()) } else { Err(format!("{good} applied, {bad} refused, {units} rows")) }
    })
}

#[test]
fn audited_i3_a_refusal_by_a_guard_names_its_agent_its_code_and_reason_and_the_time_of_the_act_it_was_judged_at() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::NotSensitive).await?;
        let (soon, gone) = (now()?.saturating_add(HOUR), now()?.saturating_sub(HOUR));
        let done = refused(scene.writer.apply(scene.bids(BID, &[gone])?).await, late(), "a bid after the auction's end")?;
        let good = applied(scene.writer.apply(scene.bids(BID, &[soon])?).await, "a bid before it")?;
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or("the refusal has no transaction row")?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        println!("[audited_i3] the refusal is a transaction row with reason {:?}, cause {:?} and time {}; the outcome says {}", header.reason(), recorded.clone().map(|cause| cause.code()), header.time(), done.time());
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or("the act names no trigger")?;
            if named.agent() != scene.world.agent {
                return Err(String::from("an act names another agent than the one that proved it"));
            }
        }
        if recorded == Some(late()) && header.time() == done.time() && header.time() > gone && header.time() < soon { Ok(()) } else { Err(String::from("the recorded cause is not the guard's, or the recorded time is not between the two ends")) }
    })
}

#[test]
fn load_i3_four_thousand_guarded_calls_by_eight_callers_and_five_hundred_late_calls_refused() -> Result<(), String> {
    run(async {
        let scene = Arc::new(bidding(Sensitivity::NotSensitive).await?);
        let soon = now()?.saturating_add(HOUR);
        const ACTS: usize = 4_000;
        let began = Instant::now();
        let mut callers = Vec::new();
        for caller in 0..8_usize {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let command = scene.bids(BID, &[soon])?;
                    let at = Instant::now();
                    ok(scene.writer.apply(command).await, "a bid")?;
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
        let (rate, slowest) = (per_second(ACTS, ms)?, p99(&mut times)?);
        println!("[load_i3] {ACTS} guarded calls by 8 callers: {ms} ms, {rate} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", slowest / 1000);
        crate::scene::meets_floor("load_i3", rate, slowest)?;
        let gone = now()?.saturating_sub(HOUR);
        let began = Instant::now();
        let mut refused_times = Vec::new();
        for _each in 0..500_usize {
            let command = scene.bids(BID, &[gone])?;
            let at = Instant::now();
            denied(scene.writer.apply(command).await, late(), "a late bid")?;
            refused_times.push(at.elapsed().as_micros());
        }
        let refused_ms = began.elapsed().as_millis();
        println!("[load_i3] 500 late calls refused by the guard, one caller: {refused_ms} ms, {} a second, p99 {} ms", per_second(500, refused_ms)?, p99(&mut refused_times)? / 1000);
        println!("[load_i3] local figures only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        Ok(())
    })
}

#[test]
fn private_i3_the_end_time_a_guard_reads_and_the_kind_marks_sensitive_is_stored_as_ciphertext_and_not_as_the_plain_value() -> Result<(), String> {
    run(async {
        let scene = bidding(Sensitivity::Sensitive).await?;
        let soon = now()?.saturating_add(HOUR);
        let command = scene.bids(BID, &[soon])?;
        let plain_value = base::fact::FactValue::time(soon).map_err(shown)?.encode();
        let done = applied(scene.writer.apply(command).await, "a bid whose auction end is marked sensitive")?;
        let unit: Uuid = scene.started_by(done.transaction(), AUCTION).await?;
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let plain = facts.iter().any(|row| row.unit() == unit && row.attribute() == scene.names.ends && row.value().encode() == plain_value);
        println!("[private_i3] the end time the guard read, marked Sensitive by the kind, is stored as the plain value: {plain}");
        let stated = facts.iter().filter(|row| row.unit() == unit && row.attribute() == scene.names.ends).count();
        if stated != 1 {
            return Err(format!("the writer stated the argument as the end of the unit {stated} times, want 1"));
        }
        if plain { Err(String::from("a fact a kind marks Sensitive and a guard reads is stored as the plain value: no ciphertext (design.md section 10)")) } else { Ok(()) }
    })
}
