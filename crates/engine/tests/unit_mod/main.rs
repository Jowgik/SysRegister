//! A unit's mod of its kind, recorded in its kind property (founder-rulings.md, 2026-11-19, "do A": "in the unit's kind property:
//! kind, version and the unit's mod together, in its start row"): `record::start::Under` holds the mod's class and body beside the
//! kind and version, the units table holds them in two columns of its own (the units step, edited in place), the first version leaf
//! commits to them, and `judge::carried_mod` judges the mod by `judge::modded` against the version in force of the kind it names.
//! Each check is named by its bar (core-rules.md); each rule has its good case beside its refusal. No act carries a mod yet: the
//! start an act makes takes its kind property from `record::start::Under`, which holds no mod unless made by `Under::modded`, so no check here runs through the writer.
//! No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

mod act;
mod compile;
mod judged;
mod later;
mod pin_compile;

use unit::records::Stateful;
use support::row::{leaves, stored_rows};
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::kind_rules::judge::{Judged, ModJudged};
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use record::fact::Statement;
use record::line::Lines;
use record::path::Nets;
use record::refusal::Refusal as RecordRefusal;
use record::start::{Born, Modded, Start, Under};
use record::state::{Changes, Last, Version as UnitVersion, VersionRow};
use record::value::{Holdings, Permit, Sides};
use std::collections::{BTreeMap};
use std::sync::{Arc, Barrier};
use std::time::Instant;
use store::record::start::StartColumn;
use store::stored::{Cell, Kind, Reads, Row, Stored};
use unit::membership::Membership;
use unit::mods::{Mod, Shifted, shift_by};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf, Version};
use support::failure::Failure;
use fixture::standing::Blocks;
use fixture::standing::kinds_of;

const KIND: &str = "listing";
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a01);
const NOTE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a02);
const WALL: u128 = 1;
const UNIT: u128 = 3;

/// The entity kind "listing": open, then sold or held, with a note.
fn listing() -> Result<Entity, Failure> {
    Ok(no_hold()?.then("open", "held")?)
}

/// The mod of "listing" that drops the step to held: it allows less.
fn no_hold() -> Result<Entity, Failure> {
    Ok(Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::NotSensitive)).and_then(|kind| kind.then("open", "sold"))?)
}

/// The mod of "listing" that adds a state, closed, reached from sold.
fn closing() -> Result<Entity, Failure> {
    Ok(listing()?.then("sold", "closed")?)
}

/// The versions of "listing" declared one after another, `count` of them, each with the body `listing`.
fn versions(count: usize) -> Result<Vec<Version<Entity>>, Failure> {
    let mut shelf = Shelf::<Entity>::of(Uuid::from_u128(WALL));
    let mut made = Vec::new();
    for _each in 0..count {
        let (next, held) = shelf.declared(KIND, listing()?)?;
        shelf = next;
        made.push(held);
    }
    Ok(made)
}

/// Version 1 of "listing".
fn first() -> Result<Version<Entity>, Failure> {
    versions(1)?.pop().ok_or_else(|| Failure::missing("version 1", KIND))
}

/// The kind property of a unit of "listing" at the version of `base`, modded by `body`.
fn modded_under(base: &Version<Entity>, body: Entity) -> Result<Under, Failure> {
    let made = Mod::of(base, body)?;
    Ok(Under::modded(KIND, base.version(), Modded::of(made.class().number(), &made.encoded())?)?)
}

/// The kind property of a unit of "listing" at version 1, modded by the body of `base`'s mod `body` stated under the class `class`.
fn classed_under(base: &Version<Entity>, body: Entity, class: i64) -> Result<Under, Failure> {
    let made = Mod::of(base, body)?;
    Ok(Under::modded(KIND, 1, Modded::of(class, &made.encoded())?)?)
}

fn plain() -> Result<Under, Failure> {
    Ok(Under::of(KIND, 1)?)
}

/// A standing of no block, as the wall's memory is today.
fn no_blocks() -> Blocks {
    Blocks { held: BTreeMap::new() }
}

fn judge(kinds: &WallKinds, under: &Under, standing: &Blocks) -> Result<Option<Judged>, Rule> {
    kinds.carried_mod(Uuid::from_u128(UNIT), under, standing).map(|judged| match judged { ModJudged::Judged(own) => Some(own), ModJudged::NoMod => None })
}

/// The judgment of a mod that must be made: refused or carrying no mod is a failure.
fn judgment(kinds: &WallKinds, under: &Under) -> Result<Judged, Failure> {
    judge(kinds, under, &no_blocks())?.ok_or_else(|| Failure::missing("a mod judged", under))
}

// ---- the record: a unit started under its kind property, its leaves ----

fn no_holdings(wall: Uuid, tx: Uuid, lines: &mut Lines) -> Result<Holdings, Failure> {
    let nets = Nets::of(wall, tx, &[])?;
    Ok(Holdings::of(&nets, &BTreeMap::new(), &BTreeMap::new(), lines)?)
}

fn statement(text: &str) -> Result<Statement, Failure> {
    Ok(Statement::assert(Fact::of(NOTE, FactValue::text(text)?)))
}

fn closed_sides() -> Sides {
    Sides::declare(Permit::Refused, Permit::Refused)
}

/// A unit started under `under`, then changed `later` times: its versions, its start and the rows its start made.
struct Made {
    versions: Vec<UnitVersion>,
    start: Start,
    first_rows: Changes,
}

fn made(unit: u128, under: &Under, later: u128) -> Result<Made, Failure> {
    let (wall, unit) = (Uuid::from_u128(WALL), Uuid::from_u128(unit));
    let tx = Uuid::from_u128(1_000);
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let started = Start::begin(wall, tx, unit, Born::of(closed_sides(), under.clone()), &mut lines, &[statement("open")?], &held)?;
    let first = VersionRow::following(&Last::Never, started.changes(), wall, tx, 1_000_000)?;
    let first_rows = started.changes().clone();
    let (start, _rows) = started.into_parts();
    let mut versions = vec![first];
    for step in 0..later {
        let tx = Uuid::from_u128(2_000_u128.checked_add(step).ok_or_else(|| Failure::overflow("a number past its range"))?);
        let mut lines = Lines::begin();
        let held = no_holdings(wall, tx, &mut lines)?;
        let rows = Changes::of(&start, wall, tx, &mut lines, &[statement(&format!("step {step}"))?], &held)?;
        let last = Last::Was(versions.last().ok_or_else(|| Failure::missing("a version", "the versions made"))?.clone());
        let time = 2_000_000_i64.checked_add(i64::try_from(step)?).ok_or_else(|| Failure::overflow("a time past its range"))?;
        versions.push(VersionRow::following(&last, &rows, wall, tx, time)?);
    }
    Ok(Made { versions, start, first_rows })
}

/// The first version of `built` held to its chain against the kind property `under`, as a reader holds a stored row.
fn held_under(built: &Made, under: &Under) -> Result<Result<UnitVersion, RecordRefusal>, Failure> {
    let row = built.versions.first().ok_or_else(|| Failure::missing("a version", "the versions made"))?.row().kept();
    let stored = row.changes(stored_rows(built.first_rows.clone()))?;
    Ok(row.held(&Last::Never, &stored.under(under)))
}

/// The cells of a row as the store decodes them, by the store's one statement of it (`Cell::read_back`).
fn decoded(cells: Vec<Cell>) -> Vec<Cell> {
    cells.into_iter().map(Cell::read_back).collect()
}

/// A start of fresh ids under `under`, as the store writes it.
fn stored_start(under: &Under) -> Result<Start, Failure> {
    let (wall, tx, unit) = (base::id::issue(), base::id::issue(), base::id::issue());
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let started = Start::begin(wall, tx, unit, Born::of(closed_sides(), under.clone()), &mut lines, &[statement("open")?], &held)?;
    Ok(started.into_parts().0)
}

fn read_back(cells: &[Cell]) -> Result<Start<Read>, RecordRefusal> {
    Start::<Read>::read(&Row::of(Start::<Read>::columns(), cells))
}

// ---- bar 1, immutable ----

#[test]
fn immutable_a_mod_forged_in_a_stored_start_row_is_named_by_the_first_leaf() -> Result<(), Failure> {
    let base = first()?;
    let true_kind = modded_under(&base, no_hold()?)?;
    let built = made(UNIT, &true_kind, 1)?;
    let held = held_under(&built, &true_kind)?;
    let dropped = held_under(&built, &plain()?)?;
    let other_body = held_under(&built, &modded_under(&base, closing()?)?)?;
    let other_class = held_under(&built, &classed_under(&base, no_hold()?, <Membership as Body>::CLASS.number())?)?;
    let forged = RecordRefusal::VersionNotOfItsChain;
    support::say!(
        "[immutable] a stored version 1 of a modded unit held against its true kind property: {}; with the mod removed: {dropped:?}; another body: {other_body:?}; another class: {other_class:?} ({})",
        held.is_ok(),
        forged.code()
    );
    if held.is_ok() && dropped == Err(forged.clone()) && other_body == Err(forged.clone()) && other_class == Err(forged.clone()) { Ok(()) } else { Err(Failure::unequal("version 1 under its true kind property, with the mod removed, another body and another class", &("held", &forged, &forged, &forged), &(held, dropped, other_body, other_class))) }
}

// ---- bar 2, deterministic ----

#[test]
fn deterministic_the_same_modded_start_gives_the_same_leaves_every_time_and_the_mod_changes_them() -> Result<(), Failure> {
    let base = first()?;
    let firsts = leaves(&made(UNIT, &modded_under(&base, no_hold()?)?, 4)?.versions);
    let mut same = 0_usize;
    for _again in 0_i32..50_i32 {
        if leaves(&made(UNIT, &modded_under(&base, no_hold()?)?, 4)?.versions) == firsts {
            same += 1;
        }
    }
    let unmodded = leaves(&made(UNIT, &plain()?, 4)?.versions);
    let differing = firsts.iter().zip(unmodded.iter()).filter(|(left, right)| left != right).count();
    support::say!("[deterministic] 50 replays of a modded 5-version chain: {same} gave the same 5 leaves; the same chain with no mod: {differing} of 5 leaves differ");
    if same == 50 && differing == 5 { Ok(()) } else { Err(Failure::unequal("the replays equal to the first, and the leaves the mod changes", &(50, 5), &(same, differing))) }
}

// ---- bar 3, SSOT ----

#[test]
fn ssot_the_mod_is_held_in_the_start_row_alone_and_a_later_version_takes_it_from_there() -> Result<(), Failure> {
    let base = first()?;
    let under = modded_under(&base, no_hold()?)?;
    let start = stored_start(&under)?;
    let back = read_back(&decoded(start.cells()?))?;
    let whole = back == start.kept() && back.under() == &under;
    let built = made(UNIT, &under, 1)?;
    let second = built.versions.get(1).ok_or_else(|| Failure::missing("version 2", "the versions made"))?.row().kept();
    let (wall, tx) = (Uuid::from_u128(WALL), Uuid::from_u128(2_000));
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let rows = Changes::of(&built.start, wall, tx, &mut lines, &[statement("step 0")?], &held)?;
    let stored = second.changes(stored_rows(rows))?;
    let again = second.rebuilt(&Last::Was(built.versions.first().ok_or_else(|| Failure::missing("version 1", "the versions made"))?.clone()), &stored.under(built.start.under()))?;
    support::say!("[ssot] a modded start row written and read back whole: {whole}; version 2 rebuilt from its stored rows and the start's kind property: equal {}", again == second);
    if whole && again == second { Ok(()) } else { Err(Failure::unequal("the start row read back whole, and version 2 rebuilt equal", &(true, true), &(whole, again == second))) }
}

// ---- bar 4, connected ----

#[test]
fn connected_a_mod_of_a_kind_the_wall_does_not_hold_is_refused_and_one_it_holds_is_judged() -> Result<(), Failure> {
    let base = first()?;
    let under = modded_under(&base, no_hold()?)?;
    let good = judge(&kinds_of(std::slice::from_ref(&base))?, &under, &no_blocks());
    let refused = judge(&WallKinds::of(base::id::issue()), &under, &no_blocks());
    support::say!("[connected] a mod of a kind in force: {good:?}; of a kind the wall does not hold: {refused:?} ({})", Rule::UnitOfNoKindInForce.code());
    if matches!(good, Ok(Some(_))) && refused == Err(Rule::UnitOfNoKindInForce) { Ok(()) } else { Err(Failure::unrefused(&Rule::UnitOfNoKindInForce, &refused).within(&("the good case", good))) }
}

// ---- bar 5, correct ----

#[test]
fn correct_a_mod_of_the_kind_in_force_is_judged_for_what_it_does_and_a_unit_with_none_carries_none() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let tightens = judgment(&kinds, &modded_under(&base, no_hold()?)?)?;
    let adds = judgment(&kinds, &modded_under(&base, closing()?)?)?;
    let same_body = Mod::<Entity>::stored(base.class().number(), KIND, base.version(), &base.encoded())?;
    let same = judgment(&kinds, &Under::modded(KIND, base.version(), Modded::of(same_body.class().number(), &same_body.encoded())?)?)?;
    let none = judge(&kinds, &plain()?, &no_blocks())?;
    support::say!(
        "[correct] a mod that drops a step: {:?}; one that adds a state: {:?}; one that holds the kind's own body: {:?} (changes nothing {}, judged and not refused); a unit with no mod: {none:?}",
        tightens.shift(),
        adds.shift(),
        same.shift(),
        same.shift().is_none()
    );
    let right = *tightens.shift() == shift_by([unit::mods::Change::Tightens]) && *adds.shift() == shift_by([unit::mods::Change::Adds]) && same.shift().is_none() && none.is_none();
    if right { Ok(()) } else { Err(Failure::unequal("the judgments of the four units", &("tightens", "adds", "changes nothing", "no mod"), &(tightens, adds, same, none))) }
}

#[test]
fn correct_a_mod_of_another_class_than_the_kind_is_refused_class_mismatch_beside_one_of_its_class() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let good = judge(&kinds, &classed_under(&base, no_hold()?, <Entity as Body>::CLASS.number())?, &no_blocks());
    let refused = judge(&kinds, &classed_under(&base, no_hold()?, <Membership as Body>::CLASS.number())?, &no_blocks());
    support::say!("[correct] a mod of the kind's class: {good:?}; a mod of the membership class on an entity kind: {refused:?} ({})", KindRefusal::ClassMismatch.code());
    if matches!(good, Ok(Some(_))) && refused == Err(Rule::Unit(KindRefusal::ClassMismatch)) { Ok(()) } else { Err(Failure::unrefused(&KindRefusal::ClassMismatch, &refused).within(&("the good case", good))) }
}

#[test]
fn correct_a_mod_of_a_class_no_kind_has_is_refused_class_unknown_beside_one_of_a_class() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let good = judge(&kinds, &classed_under(&base, no_hold()?, <Entity as Body>::CLASS.number())?, &no_blocks());
    let refused = judge(&kinds, &classed_under(&base, no_hold()?, 9_999)?, &no_blocks());
    support::say!("[correct] a mod of class 9999: {refused:?} ({}); beside a mod of the entity class: {good:?}", KindRefusal::ClassUnknown.code());
    if matches!(good, Ok(Some(_))) && refused == Err(Rule::Unit(KindRefusal::ClassUnknown)) { Ok(()) } else { Err(Failure::unrefused(&KindRefusal::ClassUnknown, &refused).within(&("the good case", good))) }
}

#[test]
fn correct_a_mod_of_a_version_other_than_the_one_in_force_is_refused_mod_kind_wrong_beside_one_of_the_version_in_force() -> Result<(), Failure> {
    let both = versions(2)?;
    let (one, two) = (both.first().ok_or_else(|| Failure::missing("version 1", "the versions made"))?, both.get(1).ok_or_else(|| Failure::missing("version 2", "the versions made"))?);
    let kinds = kinds_of(&both)?;
    let good = judge(&kinds, &modded_under(two, no_hold()?)?, &no_blocks());
    let refused = judge(&kinds, &modded_under(one, no_hold()?)?, &no_blocks());
    support::say!("[correct] a mod of version 2, in force: {good:?}; a mod of version 1 while 2 is in force: {refused:?} ({})", KindRefusal::ModKindWrong.code());
    if matches!(good, Ok(Some(_))) && refused == Err(Rule::Unit(KindRefusal::ModKindWrong)) { Ok(()) } else { Err(Failure::unrefused(&KindRefusal::ModKindWrong, &refused).within(&("the good case", good))) }
}

#[test]
fn correct_a_mod_judged_names_every_block_that_contains_the_unit_and_none_where_none_does() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let under = modded_under(&base, no_hold()?)?;
    let (one, two) = (Uuid::from_u128(11), Uuid::from_u128(12));
    let inside = judge(&kinds, &under, &Blocks { held: BTreeMap::from([(Uuid::from_u128(UNIT), vec![one, two])]) })?.ok_or_else(|| Failure::missing("a mod judged", &under))?;
    let outside = judgment(&kinds, &under)?;
    // The wall's memory holds no block (design.md 4, Block: "Not designed"): on a wall every mod is judged against no block, so the
    // judgment against blocks refuses nothing. Printed here, not hidden.
    support::say!("[correct] a mod of a unit inside two blocks is judged against {:?}; on a wall today against {:?}: no block exists, so no block refuses a mod", inside.blocks(), outside.blocks());
    if *inside.blocks() == engine::kind_rules::act_plan::Blocks::Containing(vec![one, two]) && *outside.blocks() == engine::kind_rules::act_plan::Blocks::Containing(Vec::new()) && inside.shift() == outside.shift() { Ok(()) } else { Err(Failure::unequal("the mod judged inside two blocks and in none, the shift the same", &([one, two], "no block"), &(inside, outside))) }
}

// ---- bar 6, enforced ----

#[test]
fn enforced_a_start_row_holding_half_a_mod_is_refused_stored_null_beside_a_whole_one_and_none() -> Result<(), Failure> {
    let base = first()?;
    let cells = decoded(stored_start(&modded_under(&base, no_hold()?)?)?.cells()?);
    let place = |column: StartColumn| Start::<Read>::columns().iter().position(|each| *each == column).ok_or_else(|| Failure::missing("this column, among those of a start row", &column));
    let without = |column: StartColumn, absent: Cell| -> Result<Vec<Cell>, Failure> {
        let mut changed = cells.clone();
        let (at, held) = (place(column)?, cells.len());
        let cell = changed.get_mut(at).ok_or_else(|| Failure::missing("the cell at this place, among this many", &(at, held)))?;
        *cell = absent;
        Ok(changed)
    };
    let no_class = read_back(&without(StartColumn::ModClass, Cell::Absent(Kind::Int))?);
    let no_body = read_back(&without(StartColumn::ModBody, Cell::Absent(Kind::Bytes))?);
    let whole = read_back(&cells)?;
    let unmodded = read_back(&decoded(stored_start(&plain()?)?.cells()?))?;
    let half = RecordRefusal::ModHalfStored;
    support::say!(
        "[enforced] a start row with the mod's class and no body: {no_body:?}; with the body and no class: {no_class:?} ({}); a whole mod reads back modded {}; no mod reads back with none {}",
        half.code(),
        matches!(whole.under().modding(), record::start::Modding::Modded(_)),
        matches!(unmodded.under().modding(), record::start::Modding::Unmodded)
    );
    if no_class == Err(half.clone()) && no_body == Err(half.clone()) && matches!(whole.under().modding(), record::start::Modding::Modded(_)) && matches!(unmodded.under().modding(), record::start::Modding::Unmodded) { Ok(()) } else { Err(Failure::unequal("a start row with no class, with no body, with a whole mod and with none", &(&half, &half, "modded", "unmodded"), &(no_class, no_body, whole.under().modding(), unmodded.under().modding()))) }
}

// ---- bar 7, atomic ----

#[test]
fn atomic_a_refused_mod_gives_no_judgment_and_a_refused_modded_start_makes_no_row() -> Result<(), Failure> {
    let under = modded_under(&first()?, no_hold()?)?;
    let refused = judge(&WallKinds::of(base::id::issue()), &under, &no_blocks());
    // A start whose holdings are of another transaction is refused before its row exists: no start row, so no row of its mod.
    let (wall, tx) = (Uuid::from_u128(WALL), Uuid::from_u128(1_000));
    let mut lines = Lines::begin();
    let foreign = no_holdings(wall, Uuid::from_u128(9_999), &mut lines)?;
    let begun = Start::begin(wall, tx, Uuid::from_u128(UNIT), Born::of(closed_sides(), under), &mut lines, &[statement("open")?], &foreign);
    let begun_refusal = begun.as_ref().err().cloned();
    support::say!("[atomic] a mod of no kind in force: {refused:?}; a modded start with holdings of another transaction: {begun_refusal:?}");
    if refused == Err(Rule::UnitOfNoKindInForce) && begun_refusal == Some(RecordRefusal::RowForeign) { Ok(()) } else { Err(Failure::unequal("the mod of no kind in force, and the start with holdings of another transaction", &(Rule::UnitOfNoKindInForce, RecordRefusal::RowForeign), &(refused, begun))) }
}

// ---- bar 8, isolated ----

#[test]
fn isolated_a_units_leaf_and_judgment_do_not_change_with_another_units_mod_or_another_walls_kinds() -> Result<(), Failure> {
    let base = first()?;
    let under = modded_under(&base, no_hold()?)?;
    let alone = leaves(&made(UNIT, &under, 2)?.versions);
    let _beside = made(UNIT.checked_add(1).ok_or_else(|| Failure::overflow("a number past its range"))?, &modded_under(&base, closing()?)?, 2)?;
    let after = leaves(&made(UNIT, &under, 2)?.versions);
    let in_own = judge(&kinds_of(std::slice::from_ref(&base))?, &under, &no_blocks());
    let in_other = judge(&WallKinds::of(base::id::issue()), &under, &no_blocks());
    support::say!("[isolated] a unit's chain before and after another unit was made under another mod: equal {}; judged in its wall: {}; in a wall that holds no such kind: {in_other:?}", alone == after, in_own.is_ok());
    if alone == after && matches!(in_own, Ok(Some(_))) && in_other == Err(Rule::UnitOfNoKindInForce) { Ok(()) } else { Err(Failure::unequal("the leaves unchanged by another unit, the judgment in its own wall and in another", &(true, "judged", Rule::UnitOfNoKindInForce), &(alone == after, in_own, in_other))) }
}

// ---- bar 9, concurrent ----

/// The leaves of a unit under a kind property and the judgment of that property: what each thread reads.
#[derive(Debug, PartialEq)]
struct Reading {
    leaves: Vec<[u8; 32]>,
    shift: Option<std::collections::BTreeSet<unit::mods::Change>>,
}

/// The leaves and the judgment of each kind property in `unders`.
fn each_of(kinds: &WallKinds, unders: &[Under]) -> Result<Vec<Reading>, Failure> {
    unders.iter().map(|under| Ok(Reading { leaves: leaves(&made(UNIT, under, 2)?.versions), shift: judge(kinds, under, &no_blocks())?.map(|found| found.shift().clone()) })).collect()
}

#[test]
fn concurrent_eight_threads_judging_and_hashing_the_same_mods_give_what_one_thread_gives() -> Result<(), Failure> {
    let base = first()?;
    let kinds = Arc::new(kinds_of(std::slice::from_ref(&base))?);
    let unders = Arc::new([modded_under(&base, no_hold()?)?, modded_under(&base, closing()?)?, plain()?]);
    let alone = each_of(&kinds, unders.as_slice())?;
    let barrier = Arc::new(Barrier::new(8));
    let mut tasks = Vec::new();
    for _thread in 0_i32..8_i32 {
        let (kinds, unders, barrier) = (Arc::clone(&kinds), Arc::clone(&unders), Arc::clone(&barrier));
        tasks.push(std::thread::spawn(move || -> Result<Vec<Reading>, Failure> {
            let _leader = barrier.wait();
            let mut got = Vec::new();
            for _round in 0_i32..50_i32 {
                got = each_of(&kinds, unders.as_slice())?;
            }
            Ok(got)
        }));
    }
    let mut equal = 0_usize;
    for task in tasks {
        if task.join().map_err(|panic| Failure::missing("the answer of a thread, which panicked", &panic))?? == alone {
            equal += 1;
        }
    }
    support::say!("[concurrent] 8 threads behind a barrier, 50 rounds of 3 kind properties each: {equal} of 8 equal to the single thread's");
    if equal == 8 { Ok(()) } else { Err(Failure::unequal("the threads whose readings equal those of one thread", &8, &equal)) }
}

// ---- bar 10, audited ----

#[test]
fn audited_each_refusal_of_a_mod_has_its_own_code() -> Result<(), Failure> {
    let codes = [
        ("a mod of no kind in force", Rule::UnitOfNoKindInForce.code(), "JG1253"),
        ("a mod of a class no kind has", Rule::Unit(KindRefusal::ClassUnknown).code(), "JG1201"),
        ("a mod of another class than its kind", Rule::Unit(KindRefusal::ClassMismatch).code(), "JG1202"),
        ("a mod of another version than the one in force", Rule::Unit(KindRefusal::ModKindWrong).code(), "JG1249"),
        ("a start row holding half a mod", RecordRefusal::ModHalfStored.code(), "JG333"),
        ("a mod forged under a stored first leaf", RecordRefusal::VersionNotOfItsChain.code(), "JG324"),
    ];
    let mut distinct: Vec<&str> = codes.iter().map(|(_what, code, _want)| *code).collect();
    distinct.sort_unstable();
    distinct.dedup();
    for (what, code, _want) in codes {
        support::say!("[audited] {what}: {code}");
    }
    let right = codes.iter().all(|(_what, code, want)| code == want);
    if right && distinct.len() == codes.len() { Ok(()) } else { Err(Failure::unequal("the code of each refusal (what, got, want), each its own", &"got equal to want, none twice", &codes)) }
}

// ---- bar 14, load ----

#[test]
fn load_a_hundred_thousand_modded_first_leaves_and_mod_judgments_are_timed() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let under = modded_under(&base, no_hold()?)?;
    let began = Instant::now();
    let mut last = [0_u8; 32];
    for unit in 0..100_000_u128 {
        last = made(10_000_u128.checked_add(unit).ok_or_else(|| Failure::overflow("a number past its range"))?, &under, 0)?.versions.first().ok_or_else(|| Failure::missing("a version", "the versions made"))?.leaf();
    }
    let leaves_ms = began.elapsed().as_millis();
    let began = Instant::now();
    let mut tightening = 0_usize;
    for _each in 0..100_000_u32 {
        if judgment(&kinds, &under)?.shift().does(unit::mods::Change::Tightens) {
            tightening += 1;
        }
    }
    let judged_ms = began.elapsed().as_millis();
    let load = std::fs::read_to_string("/proc/loadavg")?;
    support::say!(
        "[load] 100000 modded starts with their first leaf in {leaves_ms} ms; 100000 mods judged in {judged_ms} ms ({tightening} tightening); host load average {}; last leaf {}; a local figure on the box, not the cell-limit run",
        load.split_whitespace().take(3).collect::<Vec<_>>().join(" "),
        last.iter().take(2).map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().concat()
    );
    if tightening == 100_000 { Ok(()) } else { Err(Failure::unequal("the mods judged as tightening", &100_000, &tightening)) }
}
