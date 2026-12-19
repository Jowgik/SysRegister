//! State and its hash chain (founder-rulings.md#state and #hash-and-seal): each version of a unit is numbered
//! from 1 with no gap, never chosen by a caller, and its leaf is the one formula of `base::leaf` over the previous leaf (or
//! an explicit absence for version 1), the unit, the version, the transaction, the time and every field that changed.
//! The changes a version covers are made by the unit's start (`Changes::of`), so none is of another unit or transaction.

mod checked;
mod opened;
#[path = "../../../record/tests/common/mod.rs"]
mod common;
mod transacted;

use base::text;
use record::version;
use base::id as measure;
use base::id as attribute;
use common::{fine, want};
use base::fact::FactValue;
use record::fact::Statement;
use record::line::Lines;
use record::refusal::Refusal;
use record::start::Start;
use record::state::{Change, Changes, Last, Version, VersionRow};
use record::value::{Holdings, Permit, Sides};
use std::collections::BTreeMap;
use base::id::{self, Uuid};
use base::time;
use transaction::Header;


struct World {
    wall: Uuid,
    unit: Uuid,
    attribute: Uuid,
    measure: Uuid,
}

fn world() -> World {
    World { wall: id::issue(), unit: id::issue(), attribute: attribute::issue(), measure: measure::issue() }
}

fn time(micros: i64) -> Result<i64, String> {
    time::parse(micros).map_err(|refusal| format!("a time refused: {refusal:?}"))
}

fn open() -> Sides {
    Sides::declare(Permit::Allowed, Permit::Allowed)
}

fn statement(w: &World, text: &str) -> Result<Statement, String> {
    let value = FactValue::text(fine("a text", text::parse(text))?).map_err(|r| format!("{r:?}"))?;
    Ok(Statement::assert(checked::checked(w.attribute, &value)?))
}

/// The changes of `tx` to the unit of `w`: its facts, then the holding its paths change (each of `minors` a path to it in the
/// measure of `w` from a unit that may owe, design.md, section 5).
fn made(w: &World, tx: Uuid, facts: &[&str], minors: &[i64]) -> Result<Changes, String> {
    let begun = transacted::by(w.wall, id::issue(), 0)?;
    let at_start = no_holdings(begun.header())?;
    let started = fine("a start", { let hd = (begun.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[statement(w, "start")?], &at_start) })?;
    let (start, _at_start) = started.into_parts();
    let mut stated = Vec::new();
    for text in facts {
        stated.push(statement(w, text)?);
    }
    let by = transacted::by(w.wall, tx, 0)?;
    let moved = fine("the holdings its paths change", opened::holdings(by.header(), w.unit, open(), w.measure, minors, &BTreeMap::new())?)?;
    fine("the changes", { let hd = (by.header()).clone(); Changes::of(&start, hd.wall(), hd.id(), &mut Lines::begin(), &stated, &moved) })
}

fn first(at: i64, changes: &Changes) -> Result<Version, String> {
    fine("version 1", { let hd = (transacted::by(changes.wall(), changes.tx(), time(at)?)?.header()).clone(); VersionRow::following(&Last::Never, changes, hd.wall(), hd.id(), hd.time()) })
}

#[test]
fn deterministic_the_same_inputs_give_the_same_leaf_and_a_changed_field_changes_it() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let one = first(100, &made(&w, tx, &["a"], &[5])?)?;
    let again = first(100, &made(&w, tx, &["a"], &[5])?)?;
    if one.leaf() != again.leaf() {
        return Err(String::from("the same inputs gave two leaves"));
    }
    let others = [
        ("another fact value", first(100, &made(&w, tx, &["b"], &[5])?)?),
        ("another amount", first(100, &made(&w, tx, &["a"], &[6])?)?),
        ("another time", first(101, &made(&w, tx, &["a"], &[5])?)?),
        ("a change left out", first(100, &made(&w, tx, &["a"], &[])?)?),
        ("a second line of value", first(100, &made(&w, tx, &["a"], &[5, 1])?)?),
    ];
    for (what, other) in others {
        if other.leaf() == one.leaf() {
            return Err(format!("{what} gave the same leaf"));
        }
    }
    Ok(())
}

#[test]
fn audited_a_version_names_its_transaction_and_its_unit_and_each_changes_the_leaf() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let one = first(100, &made(&w, tx, &["a"], &[])?)?;
    if one.tx() != tx || one.unit() != w.unit || one.wall() != w.wall || one.time() != time(100)? {
        return Err(String::from("a version does not name what it was made from"));
    }
    let other_tx = id::issue();
    let by_another = first(100, &made(&w, other_tx, &["a"], &[])?)?;
    if by_another.leaf() == one.leaf() {
        return Err(String::from("another transaction gave the same leaf"));
    }
    let elsewhere = World { unit: id::issue(), ..world() };
    let of_another_unit = first(100, &made(&elsewhere, tx, &["a"], &[])?)?;
    if of_another_unit.leaf() == one.leaf() {
        return Err(String::from("another unit gave the same leaf"));
    }
    Ok(())
}

#[test]
fn deterministic_the_next_leaf_chains_the_previous_one() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let one = first(100, &changes)?;
    let two = fine("version 2", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &changes, hd.wall(), hd.id(), hd.time()) })?;
    if two.leaf() == one.leaf() {
        return Err(String::from("version 2 has the leaf of version 1 for the same changes: the previous leaf is not chained"));
    }
    let other_one = first(99, &changes)?;
    let after_other = fine("version 2 after another 1", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(other_one.clone()), &changes, hd.wall(), hd.id(), hd.time()) })?;
    if after_other.leaf() == two.leaf() {
        return Err(String::from("a different previous leaf gave the same next leaf"));
    }
    let again = fine("version 2 again", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &changes, hd.wall(), hd.id(), hd.time()) })?;
    if again.leaf() == two.leaf() { Ok(()) } else { Err(String::from("the same previous leaf gave two next leaves")) }
}

#[test]
fn deterministic_versions_never_skip_and_none_is_chosen() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let one = first(100, &changes)?;
    if one.version() != version::FIRST {
        return Err(format!("the first version is {}, not 1", one.version()));
    }
    let mut last = one;
    for want_number in 2..=6_i64 {
        last = fine("the next version", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(last.clone()), &changes, hd.wall(), hd.id(), hd.time()) })?;
        if last.version() != want_number {
            return Err(format!("the version is {}, not {want_number}", last.version()));
        }
    }
    Ok(())
}

#[test]
fn correct_a_stored_version_below_one_is_refused_and_the_last_number_has_no_next() -> Result<(), String> {
    want("version 0", version::parse(0), Refusal::VersionBelowOne)?;
    want("version -1", version::parse(-1), Refusal::VersionBelowOne)?;
    let top = fine("the highest version", version::parse(i64::MAX))?;
    want("the version after the highest", version::next(top), Refusal::VersionOverflow)?;
    let one = fine("1", version::parse(1))?;
    let two = fine("2", version::next(one))?;
    if two == 2 { Ok(()) } else { Err(format!("1 then next is {two}")) }
}

#[test]
fn connected_a_version_follows_only_its_own_unit_and_never_goes_back_in_time() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let one = first(100, &changes)?;
    let other = World { unit: id::issue(), wall: w.wall, ..world() };
    want(
        "a version after another unit's",
        { let hd = (transacted::by(other.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &made(&other, tx, &["a"], &[])?, hd.wall(), hd.id(), hd.time()) },
        Refusal::VersionOfAnotherUnit,
    )?;
    let elsewhere = world();
    want(
        "a version after another wall's",
        { let hd = (transacted::by(elsewhere.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &made(&World { unit: w.unit, ..elsewhere }, tx, &["a"], &[])?, hd.wall(), hd.id(), hd.time()) },
        Refusal::VersionOfAnotherUnit,
    )?;
    want(
        "a version dated before the last",
        { let hd = (transacted::by(w.wall, tx, time(99)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &changes, hd.wall(), hd.id(), hd.time()) },
        Refusal::Unit(base::refusal::Refusal::ClockWentBack),
    )?;
    fine("a version dated the same as the last", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(one.clone()), &changes, hd.wall(), hd.id(), hd.time()) }).map(|_same_time| ())
}

#[test]
fn connected_a_version_takes_its_time_and_its_transaction_from_its_own_transaction() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let by = transacted::by(w.wall, tx, time(100)?)?;
    let one = fine("a version of its own transaction", { let hd = (by.header()).clone(); VersionRow::following(&Last::Never, &changes, hd.wall(), hd.id(), hd.time()) })?;
    if one.time() != by.header().time() || one.tx() != by.header().id() || one.wall() != by.header().wall() {
        return Err(String::from("a version does not hold the time, the id and the wall of its transaction"));
    }
    want(
        "a version under another transaction",
        { let hd = (transacted::by(w.wall, id::issue(), time(100)?)?.header()).clone(); VersionRow::following(&Last::Never, &changes, hd.wall(), hd.id(), hd.time()) },
        Refusal::RowForeign,
    )?;
    want(
        "a version under another wall's transaction",
        { let hd = (transacted::by(id::issue(), tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Never, &changes, hd.wall(), hd.id(), hd.time()) },
        Refusal::RowForeign,
    )?;
    let again = fine("the stored version made again", one.row().rebuilt(&Last::Never, &changes))?;
    if again != one.row() {
        return Err(String::from("a stored version made again from its own changes differs from itself"));
    }
    want(
        "a stored version made again from another transaction's changes",
        one.row().rebuilt(&Last::Never, &made(&w, id::issue(), &["a"], &[])?),
        Refusal::RowForeign,
    )?;
    let other = World { unit: id::issue(), wall: w.wall, ..world() };
    want("a stored version made again from another unit's changes", one.row().rebuilt(&Last::Never, &made(&other, tx, &["a"], &[])?), Refusal::RowForeign)
}

/// What the seal compares a stored row with (`remade`) is made only from the version's own wall, unit and transaction.
#[test]
fn connected_a_stored_version_remade_for_the_seal_takes_only_its_own_changes() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let one = first(100, &changes)?;
    let again = fine("the stored version remade from its own changes", one.row().remade(record::state::Before::First, &changes))?;
    if again != one.row() {
        return Err(String::from("a stored version remade from its own changes differs from itself"));
    }
    want("a stored version remade from another transaction's changes", one.row().remade(record::state::Before::First, &made(&w, id::issue(), &["a"], &[])?), Refusal::RowForeign)?;
    let other = World { unit: id::issue(), wall: w.wall, ..world() };
    want("a stored version remade from another unit's changes", one.row().remade(record::state::Before::First, &made(&other, tx, &["a"], &[])?), Refusal::RowForeign)?;
    let walled = World { wall: id::issue(), unit: w.unit, ..world() };
    want("a stored version remade from another wall's changes", one.row().remade(record::state::Before::First, &made(&walled, tx, &["a"], &[])?), Refusal::RowForeign)
}

#[test]
fn connected_changes_read_from_the_store_are_of_one_unit_and_transaction_and_a_change_is_never_empty() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let other = World { unit: id::issue(), wall: w.wall, ..world() };
    let (own_facts, _own_lines) = made(&w, tx, &["a"], &[])?.into_rows();
    let own: Vec<Change> = own_facts.into_iter().map(Change::Fact).collect();
    // The wall, the unit and the transaction the rows are read against are a stored version's own.
    let stored = |of: Uuid| -> Result<Version, String> {
        fine("a stored version", { let hd = (transacted::by(w.wall, of, time(100)?)?.header()).clone(); VersionRow::following(&Last::Never, &made(&w, of, &["a"], &[])?, hd.wall(), hd.id(), hd.time()) })
    };
    let version = stored(tx)?;
    fine("the rows of its own unit and transaction", version.row().changes(own.clone())).map(|_stored| ())?;
    let (foreign_facts, _foreign_lines) = made(&other, tx, &["a"], &[])?.into_rows();
    let foreign: Vec<Change> = foreign_facts.into_iter().map(Change::Fact).collect();
    want("a change of another unit", version.row().changes(foreign), Refusal::RowForeign)?;
    want("a change of another transaction", stored(id::issue())?.row().changes(own), Refusal::RowForeign)?;
    // The first version of a unit may be made by a start that states no fact and moves no value (Start::begin admits it: "The core
    // sets no minimum count of facts"); a later version needs a change.
    fine("a stored first version with no change", version.row().changes(Vec::new())).map(|_stored| ())?;
    let later = fine("a later version", { let hd = (transacted::by(w.wall, tx, time(200)?)?.header()).clone(); VersionRow::following(&Last::Was(version.clone()), &made(&w, tx, &["a"], &[])?, hd.wall(), hd.id(), hd.time()) })?;
    want("a stored later version with no change", later.row().changes(Vec::new()), Refusal::VersionWithoutChange)?;
    let begun = transacted::by(w.wall, id::issue(), 0)?;
    let started = fine("a start", { let hd = (begun.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[], &no_holdings(begun.header())?) })?;
    let (start, _at_start) = started.into_parts();
    let by = transacted::by(w.wall, tx, 0)?;
    want("an ask with no change", { let hd = (by.header()).clone(); Changes::of(&start, hd.wall(), hd.id(), &mut Lines::begin(), &[], &no_holdings(by.header())?) }, Refusal::VersionWithoutChange)
}

#[test]
fn correct_a_version_read_back_is_the_last_one_a_new_version_follows_only_when_its_chain_makes_it() -> Result<(), String> {
    let w = world();
    let tx = id::issue();
    let changes = made(&w, tx, &["a"], &[])?;
    let one = first(100, &changes)?;
    // The good case: the stored row of version 1, held to its chain from no version and its own changes, is the last version.
    let held = fine("version 1 read back and held", one.row().kept().held(&Last::Never, &changes))?;
    if held != one {
        return Err(String::from("a version held to its chain is not the version that was made"));
    }
    let two = fine("version 2", { let hd = (transacted::by(w.wall, tx, time(100)?)?.header()).clone(); VersionRow::following(&Last::Was(held.clone()), &changes, hd.wall(), hd.id(), hd.time()) })?;
    fine("version 2 read back and held after version 1", two.row().kept().held(&Last::Was(held), &changes)).map(|_held| ())?;
    // A stored row whose leaf no formula made, and version 2 held as if no version were before it: each refused.
    let forged = fine("a row read back", VersionRow::stored(w.wall, w.unit, version::FIRST, tx, time(100)?, [0; 32]))?;
    want("a stored version with a leaf of its own", forged.held(&Last::Never, &changes), Refusal::VersionNotOfItsChain)?;
    want("version 2 held as if it were the first", two.row().kept().held(&Last::Never, &changes), Refusal::VersionNotOfItsChain)
}

/// The holdings of a transaction whose paths move nothing: none.
pub(crate) fn no_holdings(by: &Header<engine::cause::Cause, base::mark::Lent>) -> Result<Holdings, String> {
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    opened::holdings(by, id::issue(), sides, measure::issue(), &[], &BTreeMap::new())?.map_err(|r| format!("no holdings refused: {r:?}"))
}
