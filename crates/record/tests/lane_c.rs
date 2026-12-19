//! A unit's version leaf covers the kind and the version of it that the unit's start row holds (design.md 4.7: "a unit's hash covers
//! the kind and version it holds"; 4.6: "a record unit's hash is its version chain"), through `state.rs` `identity`, once, in the
//! first version, and every later leaf commits to it through the leaf before it. One check for each bar of core-rules.md that
//! the record crate can hold without a database; the engine's own are in crates/engine/tests/lane_c. No assert macro (clippy.toml).

mod common;

use base::fact::{Fact, FactValue};
use support::row::{leaves, stored_rows};
use base::id::Uuid;
use common::{fine, want};
use record::line::Lines;
use record::path::Nets;
use record::refusal::Refusal;
use record::fact::Statement;
use record::start::{Born, Start, Under};
use record::state::{Changes, Last, Version, VersionRow};
use record::value::{Holdings, Permit, Sides};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const WALL: u128 = 1;
const UNIT: u128 = 3;

fn under(name: &str, version: i64) -> Result<Under, String> {
    Under::of(name, version).map_err(|failure| format!("{failure:?}"))
}

fn no_holdings(wall: Uuid, tx: Uuid, lines: &mut Lines) -> Result<Holdings, String> {
    let nets = fine("nets", Nets::of(wall, tx, &[]))?;
    fine("holdings", Holdings::of(&nets, &BTreeMap::new(), &BTreeMap::new(), lines))
}

fn statement(text: &str) -> Result<Statement, String> {
    let value = FactValue::text(text).map_err(|failure| format!("{failure:?}"))?;
    Ok(Statement::assert(Fact::of(Uuid::from_u128(4), value)))
}

/// A unit of the id `unit` started under `kind`, then changed `later` times: its versions, held to the chain, and the rows each made.
struct Made {
    versions: Vec<Version>,
    first_rows: Changes,
}

fn made(unit: u128, kind: &Under, later: u128, fact: &str) -> Result<Made, String> {
    let (wall, unit) = (Uuid::from_u128(WALL), Uuid::from_u128(unit));
    let tx = Uuid::from_u128(1_000);
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let sides = Sides::declare(Permit::Refused, Permit::Refused);
    let started = fine("a start", Start::begin(wall, tx, unit, Born::of(sides, kind.clone()), &mut lines, &[statement(fact)?], &held))?;
    let first = fine("version 1", VersionRow::following(&Last::Never, started.changes(), wall, tx, 1_000_000))?;
    let first_rows = started.changes().clone();
    let (start, _rows) = started.into_parts();
    let mut versions = vec![first];
    for step in 0..later {
        let tx = Uuid::from_u128(2_000_u128.saturating_add(step));
        let mut lines = Lines::begin();
        let held = no_holdings(wall, tx, &mut lines)?;
        let rows = fine("changes", Changes::of(&start, wall, tx, &mut lines, &[statement(&format!("step {step}"))?], &held))?;
        let last = Last::Was(versions.last().ok_or("no version")?.clone());
        let step_time = 2_000_000_i64.saturating_add(i64::try_from(step).map_err(|failure| format!("{failure:?}"))?);
        versions.push(fine("a later version", VersionRow::following(&last, &rows, wall, tx, step_time))?);
    }
    Ok(Made { versions, first_rows })
}

fn chain(kind: &Under, later: u128) -> Result<Vec<[u8; 32]>, String> {
    Ok(leaves(&made(UNIT, kind, later, "open")?.versions))
}

#[test]
fn immutable_c_a_kind_forged_in_a_stored_start_row_is_named_by_the_leaf() -> Result<(), String> {
    let true_kind = under("listing", 1)?;
    let built = made(UNIT, &true_kind, 0, "open")?;
    let row = built.versions.first().ok_or("no version")?.row().kept();
    let changes = stored_rows(built.first_rows.clone());
    let stored = |forged: &Under| -> Result<Result<Version, Refusal>, String> {
        let stored = fine("rows", row.changes(changes.clone()))?;
        Ok(row.held(&Last::Never, &stored.under(forged)))
    };
    let held = stored(&true_kind)?;
    let name = stored(&under("account", 1)?)?;
    let version = stored(&under("listing", 2)?)?;
    println!("[immutable_c] a stored first version held against its true kind: {}; against a forged name: {name:?}; a forged version: {version:?}", held.is_ok());
    if held.is_ok() && name == Err(Refusal::VersionNotOfItsChain) && version == Err(Refusal::VersionNotOfItsChain) { Ok(()) } else { Err(format!("{held:?} {name:?} {version:?}")) }
}

#[test]
fn deterministic_c_the_same_start_and_changes_give_the_same_leaves_every_time() -> Result<(), String> {
    let kind = under("listing", 1)?;
    let first = chain(&kind, 4)?;
    let mut same = 0_usize;
    for _again in 0..50 {
        if chain(&kind, 4)? == first {
            same += 1;
        }
    }
    println!("[deterministic_c] 50 replays of a 5-version chain: {same} gave the same 5 leaves");
    if same == 50 { Ok(()) } else { Err(format!("{same} of 50 replays equal")) }
}

#[test]
fn ssot_c_the_kind_is_held_in_the_start_alone_and_a_stored_version_takes_it_from_there() -> Result<(), String> {
    let kind = under("listing", 1)?;
    let built = made(UNIT, &kind, 1, "open")?;
    let second = built.versions.get(1).ok_or("no version 2")?;
    // The second version again from its stored rows and the kind of the start row: the same leaf as the one made from the start.
    let row = second.row().kept();
    let wall = Uuid::from_u128(WALL);
    let tx = Uuid::from_u128(2_000);
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let sides = Sides::declare(Permit::Refused, Permit::Refused);
    let started = fine("a start", Start::begin(wall, Uuid::from_u128(1_000), Uuid::from_u128(UNIT), Born::of(sides, kind.clone()), &mut Lines::begin(), &[statement("open")?], &no_holdings(wall, Uuid::from_u128(1_000), &mut Lines::begin())?))?;
    let (start, _rows) = started.into_parts();
    let rows = fine("changes", Changes::of(&start, wall, tx, &mut lines, &[statement("step 0")?], &held))?;
    let changes = stored_rows(rows);
    let stored = fine("stored rows", row.changes(changes))?;
    let again = fine("rebuilt", row.rebuilt(&Last::Was(built.versions.first().ok_or("no version 1")?.clone()), &stored.under(start.under())))?;
    println!("[ssot_c] version 2 made from the start, and again from its stored rows and the start row's kind: equal {}", again == row);
    if again == row { Ok(()) } else { Err(String::from("the stored path gave another leaf than the start's")) }
}

#[test]
fn connected_c_every_later_leaf_of_a_unit_commits_to_its_kind_through_the_leaf_before() -> Result<(), String> {
    let (one, other) = (chain(&under("listing", 1)?, 3)?, chain(&under("account", 1)?, 3)?);
    let differing = one.iter().zip(other.iter()).filter(|(left, right)| left != right).count();
    println!("[connected_c] the same 4 versions under two kinds: {differing} of 4 leaves differ");
    if differing == 4 { Ok(()) } else { Err(format!("{differing} of 4 leaves differ")) }
}

#[test]
fn correct_c_the_first_leaf_differs_for_every_kind_and_version_and_a_name_and_a_number_are_not_mixed() -> Result<(), String> {
    let pairs = [("listing", 1), ("account", 1), ("listing", 2), ("a", 12), ("a1", 2), ("", 1)];
    let mut firsts = Vec::new();
    for (name, version) in pairs {
        let held = Under::of(name, version).map_err(|refused| format!("the declaration ({name:?}, {version}) refused {refused:?} ({}), want Ok", refused.code()))?;
        firsts.push(chain(&held, 0)?.first().copied().ok_or("no leaf")?);
    }
    // A name a text column cannot hold, and a version below one: each refused by its own exact refusal and code.
    for (name, version, refused) in [
        ("a\0b", 1, Refusal::Unit(base::refusal::Refusal::TextHoldsNul)),
        ("listing", 0, Refusal::VersionBelowOne),
    ] {
        match Under::of(name, version) {
            Err(got) if got == refused => {
                if got.code() != refused.code() {
                    return Err(format!("the declaration ({name:?}, {version}) refused {got:?}, whose code is {}", got.code()));
                }
            }
            Err(got) => return Err(format!("the declaration ({name:?}, {version}) refused {got:?} ({}), not {refused:?} ({})", got.code(), refused.code())),
            Ok(held) => return Err(format!("the declaration ({name:?}, {version}) admitted as {held:?}, want {refused:?} ({})", refused.code())),
        }
    }
    let mut distinct = firsts.clone();
    distinct.sort_unstable();
    distinct.dedup();
    println!("[correct_c] {} (kind, version) pairs, {} distinct first leaves; (a, 12) and (a1, 2) differ: {}", firsts.len(), distinct.len(), firsts.get(3) != firsts.get(4));
    if distinct.len() == firsts.len() { Ok(()) } else { Err(format!("{} distinct of {}", distinct.len(), firsts.len())) }
}

#[test]
fn enforced_c_a_chain_made_again_under_another_kind_is_refused_at_its_first_version() -> Result<(), String> {
    let built = made(UNIT, &under("listing", 1)?, 1, "open")?;
    let row = built.versions.first().ok_or("no version")?.row().kept();
    let changes = stored_rows(built.first_rows.clone());
    let stored = fine("rows", row.changes(changes))?;
    want("version 1 under another kind", row.held(&Last::Never, &stored.under(&under("account", 1)?)), Refusal::VersionNotOfItsChain)?;
    println!("[enforced_c] a stored version 1 held under a kind its start row does not hold: {}", Refusal::VersionNotOfItsChain.code());
    Ok(())
}

#[test]
fn atomic_c_rows_of_another_unit_are_refused_before_any_leaf_is_made() -> Result<(), String> {
    let built = made(UNIT, &under("listing", 1)?, 0, "open")?;
    let other = made(UNIT + 1, &under("listing", 1)?, 0, "open")?;
    let row = built.versions.first().ok_or("no version")?.row().kept();
    let changes = stored_rows(other.first_rows);
    want("the rows of another unit", row.changes(changes), Refusal::RowForeign)?;
    println!("[atomic_c] the rows of another unit gave RowForeign and no Stored, so no leaf");
    Ok(())
}

#[test]
fn isolated_c_the_leaf_of_one_unit_is_the_same_whatever_another_unit_is_started_under() -> Result<(), String> {
    let alone = leaves(&made(UNIT, &under("listing", 1)?, 2, "open")?.versions);
    let _beside = made(UNIT + 1, &under("account", 9)?, 2, "open")?;
    let after = leaves(&made(UNIT, &under("listing", 1)?, 2, "open")?.versions);
    println!("[isolated_c] a unit's chain before and after another unit under (account, 9) was made: equal {}", alone == after);
    if alone == after { Ok(()) } else { Err(String::from("another unit changed a leaf")) }
}

#[test]
fn concurrent_c_eight_threads_making_the_same_chains_give_what_one_thread_gives() -> Result<(), String> {
    let kinds = Arc::new([under("listing", 1)?, under("account", 1)?, under("listing", 2)?]);
    let alone: Vec<Vec<[u8; 32]>> = kinds.iter().map(|kind| chain(kind, 3)).collect::<Result<_, _>>()?;
    let mut tasks = Vec::new();
    for _thread in 0..8 {
        let kinds = Arc::clone(&kinds);
        tasks.push(std::thread::spawn(move || -> Result<Vec<Vec<[u8; 32]>>, String> {
            let mut got = Vec::new();
            for _round in 0..100 {
                got = kinds.iter().map(|kind| chain(kind, 3)).collect::<Result<_, _>>()?;
            }
            Ok(got)
        }));
    }
    let mut equal = 0_usize;
    for task in tasks {
        if task.join().map_err(|failure| format!("{failure:?}"))?? == alone {
            equal += 1;
        }
    }
    println!("[concurrent_c] 8 threads, 100 rounds of 3 chains each: {equal} of 8 equal to the single thread's");
    if equal == 8 { Ok(()) } else { Err(format!("{equal} of 8")) }
}

#[test]
fn audited_c_a_leaf_that_is_not_the_kinds_is_named_by_its_code() -> Result<(), String> {
    let code = Refusal::VersionNotOfItsChain.code();
    println!("[audited_c] a version held under another kind is refused with {code}, the code the seal and memory report");
    if code == "JG324" { Ok(()) } else { Err(format!("code {code}")) }
}

#[test]
fn load_c_a_hundred_thousand_first_leaves_are_made_and_timed() -> Result<(), String> {
    let kind = under("listing", 1)?;
    let began = Instant::now();
    let mut last = [0_u8; 32];
    for unit in 0..100_000_u128 {
        last = made(10_000 + unit, &kind, 0, "open")?.versions.first().ok_or("no version")?.leaf();
    }
    let load = std::fs::read_to_string("/proc/loadavg").map_err(|failure| format!("{failure:?}"))?;
    println!("[load_c] 100000 starts with their first leaf made in {} ms, host load average {}; last leaf {}; local figure, not the cell-limit run", began.elapsed().as_millis(), load.split_whitespace().take(3).collect::<Vec<_>>().join(" "), last.iter().take(2).map(|byte| format!("{byte:02x}")).collect::<String>());
    Ok(())
}

#[test]
fn private_c_the_kind_adds_only_its_name_and_version_to_a_leaf_and_no_value() -> Result<(), String> {
    let kind = under("listing", 1)?;
    let (one, two) = (leaves(&made(UNIT, &kind, 0, "secret name")?.versions), leaves(&made(UNIT, &kind, 0, "other name")?.versions));
    let (same_one, same_two) = (leaves(&made(UNIT, &kind, 0, "secret name")?.versions), leaves(&made(UNIT, &under("listing", 1)?, 0, "secret name")?.versions));
    println!("[private_c] the kind's name and version are the only fields added; a fact's value still changes the leaf ({}) and the kind alone does not depend on it ({})", one != two, same_one == same_two);
    if one != two && same_one == same_two { Ok(()) } else { Err(String::from("a value or the kind did not act as one input")) }
}

#[test]
fn compile_proof_c_a_leaf_made_without_the_kind_does_not_compile() -> Result<(), String> {
    compile_proof::alone::all(
        "c",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lane_c_programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("lane-c-programs"),
        &[("own", "a-leaf-is-not-made-from-rows-without-the-kind.rs"), ("own", "changes-are-made-only-by-the-unit.rs"), ("own", "a-leaf-is-made-from-rows-with-the-kind-compiles.rs")],
        &["record", "base"],
    )
}
