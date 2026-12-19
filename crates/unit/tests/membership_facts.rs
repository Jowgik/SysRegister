//! The facts a node of a Membership kind holds (design.md section 3: a structural node holds "declared facts"; founder-rulings.md,
//! 2026-11-17: "facts are kinds"). The kind declares each attribute, sensitive or not, as Entity does; a node fact of any other
//! attribute is refused with `AttributeNotInKind` (JG1205). Each refusal is checked by its variant, beside its good case.

use base::id::{self, Uuid};
use unit::membership::{Count, Direction, Membership, Stating};
use unit::mods::{Change, Mod, Shifted, Shifts};
use unit::records::{Describes, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// The department kind: a node of members, holding its name and, marked sensitive, its budget.
fn department(name: Uuid, budget: Uuid) -> Result<Membership, Refusal> {
    Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)?
        .rule("open", "person", Count::any(), Count::any())?
        .fact(name, Sensitivity::NotSensitive)?
        .fact(budget, Sensitivity::Sensitive)?
        .declared()
}

#[test]
fn a_node_fact_of_a_declared_attribute_is_described_and_one_of_another_is_refused() -> Result<(), String> {
    let (name, budget, other) = (id::issue(), id::issue(), id::issue());
    let kind = department(name, budget).map_err(shown)?;
    let good = kind.describes([&name, &budget]);
    let bad = kind.describes([&name, &other]);
    if good == Ok(()) && bad == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(format!("declared facts: {good:?}, an undeclared one: {bad:?}")) }
}

#[test]
fn a_kind_declaring_no_fact_describes_none() -> Result<(), String> {
    let kind = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)?;
    let none = kind.describes([]);
    let some = kind.describes([&id::issue()]);
    if none == Ok(()) && some == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(format!("no facts: {none:?}, a fact: {some:?}")) }
}

#[test]
fn the_kind_marks_each_declared_attribute_and_none_other() -> Result<(), String> {
    let (name, budget, other) = (id::issue(), id::issue(), id::issue());
    let kind = department(name, budget).map_err(shown)?;
    let got = (kind.mark(name), kind.mark(budget), kind.mark(other));
    if got == (Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), None) { Ok(()) } else { Err(format!("marks: {got:?}")) }
}

#[test]
fn an_attribute_declared_twice_is_refused_and_declared_once_is_taken() -> Result<(), String> {
    let name = id::issue();
    let stating = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat).map_err(shown)?;
    let once = stating.clone().fact(name, Sensitivity::NotSensitive).map(|_kept| ());
    let twice = stating.fact(name, Sensitivity::NotSensitive).and_then(|held| held.fact(name, Sensitivity::Sensitive)).map(|_kept| ());
    if once == Ok(()) && twice == Err(Refusal::AttributeRepeated) { Ok(()) } else { Err(format!("once: {once:?}, twice: {twice:?}")) }
}

#[test]
fn the_declared_facts_are_stored_with_the_kind_and_read_back_the_same() -> Result<(), String> {
    let (name, budget) = (id::issue(), id::issue());
    let kind = department(name, budget).map_err(shown)?;
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("department", kind.clone()).map_err(shown)?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    let described = back.body().describes([&name]);
    let refused = back.body().describes([&id::issue()]);
    if *back.body() == kind && back.body().mark(budget) == Some(Sensitivity::Sensitive) && described == Ok(()) && refused == Err(Refusal::AttributeNotInKind) {
        Ok(())
    } else {
        Err(String::from("the stored kind lost or changed its declared facts"))
    }
}

#[test]
fn a_mod_that_adds_a_fact_adds_and_one_that_drops_a_fact_tightens() -> Result<(), String> {
    let (name, budget) = (id::issue(), id::issue());
    let base = department(name, budget).map_err(shown)?;
    let (_shelf, first) = Shelf::<Membership>::of(id::issue()).declared("department", base.clone()).map_err(shown)?;
    let wider = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(|stating| stating.fact(name, Sensitivity::NotSensitive))
        .and_then(|stating| stating.fact(budget, Sensitivity::Sensitive))
        .and_then(|stating| stating.fact(id::issue(), Sensitivity::NotSensitive))
        .and_then(Stating::declared)
        .map_err(shown)?;
    let narrower = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(|stating| stating.fact(name, Sensitivity::NotSensitive))
        .and_then(Stating::declared)
        .map_err(shown)?;
    let adds = Mod::of(&first, wider).map_err(shown)?.shift(&first).map_err(shown)?;
    let drops = Mod::of(&first, narrower).map_err(shown)?.shift(&first).map_err(shown)?;
    let same = base.shift(&base);
    if adds.does(Change::Adds) && !adds.does(Change::Tightens) && drops.does(Change::Tightens) && !drops.does(Change::Adds) && same.is_none() { Ok(()) } else { Err(format!("adds: {adds:?}, drops: {drops:?}, same: {same:?}")) }
}
