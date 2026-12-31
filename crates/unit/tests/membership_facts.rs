//! The facts a node of a Membership kind holds (design.md section 3: a structural node holds "declared facts"; founder-rulings.md,
//! 2026-11-17: "facts are kinds"). The kind declares each attribute, sensitive or not, as Entity does; a node fact of any other
//! attribute is refused with `AttributeNotInKind` (JG1205). Each refusal is checked by its variant, beside its good case.

use base::id::{self, Uuid};
use unit::membership::{Count, Direction, Membership, Stating};
use unit::mods::{Change, Mod, Shifted, Shifts};
use unit::records::{Describes, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

use support::failure::Failure;

mod common;

/// The department kind: a node of members, holding its name and, marked sensitive, its budget.
fn department(name: Uuid, budget: Uuid) -> Result<Membership, Refusal> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)?
        .rule("open", "person", Count::any(), Count::any())?
        .fact(name, Sensitivity::NotSensitive)?
        .fact(budget, Sensitivity::Sensitive)?
        .declared()
}

#[test]
fn a_node_fact_of_a_declared_attribute_is_described_and_one_of_another_is_refused() -> Result<(), Failure> {
    let (name, budget, other) = (id::issue(), id::issue(), id::issue());
    let kind = department(name, budget)?;
    let good = kind.describes([&name, &budget]);
    let bad = kind.describes([&name, &other]);
    if good == Ok(()) && bad == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(Failure::unequal("declared facts described, an undeclared one refused", &Refusal::AttributeNotInKind, &(good, bad))) }
}

#[test]
fn a_kind_declaring_no_fact_describes_none() -> Result<(), Failure> {
    let kind = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(Stating::declared)?;
    let none = kind.describes([]);
    let some = kind.describes([&id::issue()]);
    if none == Ok(()) && some == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(Failure::unequal("no facts described, a fact refused", &Refusal::AttributeNotInKind, &(none, some))) }
}

#[test]
fn the_kind_marks_each_declared_attribute_and_none_other() -> Result<(), Failure> {
    let (name, budget, other) = (id::issue(), id::issue(), id::issue());
    let kind = department(name, budget)?;
    let got = (kind.mark(name), kind.mark(budget), kind.mark(other));
    let want = (Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), None);
    if got == want { Ok(()) } else { Err(Failure::unequal("the marks of two declared attributes and another", &want, &got)) }
}

#[test]
fn an_attribute_declared_twice_is_refused_and_declared_once_is_taken() -> Result<(), Failure> {
    let name = id::issue();
    let stating = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)?;
    let once = stating.clone().fact(name, Sensitivity::NotSensitive).map(|_kept| ());
    let twice = stating.fact(name, Sensitivity::NotSensitive).and_then(|held| held.fact(name, Sensitivity::Sensitive)).map(|_kept| ());
    if once == Ok(()) && twice == Err(Refusal::AttributeRepeated) { Ok(()) } else { Err(Failure::unequal("an attribute declared once taken, twice refused", &Refusal::AttributeRepeated, &(once, twice))) }
}

#[test]
fn the_declared_facts_are_stored_with_the_kind_and_read_back_the_same() -> Result<(), Failure> {
    let (name, budget) = (id::issue(), id::issue());
    let kind = department(name, budget)?;
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("department", kind.clone())?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded())?;
    let described = back.body().describes([&name]);
    let refused = back.body().describes([&id::issue()]);
    if *back.body() == kind && back.body().mark(budget) == Some(Sensitivity::Sensitive) && described == Ok(()) && refused == Err(Refusal::AttributeNotInKind) {
        Ok(())
    } else {
        Err(Failure::unequal("the stored kind, a declared fact and another", &(kind, Refusal::AttributeNotInKind), &(back.body(), described, refused)))
    }
}

#[test]
fn a_mod_that_adds_a_fact_adds_and_one_that_drops_a_fact_tightens() -> Result<(), Failure> {
    let (name, budget) = (id::issue(), id::issue());
    let base = department(name, budget)?;
    let (_shelf, first) = Shelf::<Membership>::of(id::issue()).declared("department", base.clone())?;
    let wider = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(|stating| stating.fact(name, Sensitivity::NotSensitive))
        .and_then(|stating| stating.fact(budget, Sensitivity::Sensitive))
        .and_then(|stating| stating.fact(id::issue(), Sensitivity::NotSensitive))
        .and_then(Stating::declared)?;
    let narrower = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["person"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "person", Count::any(), Count::any()))
        .and_then(|stating| stating.fact(name, Sensitivity::NotSensitive))
        .and_then(Stating::declared)?;
    let adds = Mod::of(&first, wider)?.shift(&first)?;
    let drops = Mod::of(&first, narrower)?.shift(&first)?;
    let same = base.shift(&base);
    if adds.does(Change::Adds) && !adds.does(Change::Tightens) && drops.does(Change::Tightens) && !drops.does(Change::Adds) && same.is_none() { Ok(()) } else { Err(Failure::unequal("a fact added, a fact dropped, nothing changed", "adds, tightens, nothing", &(adds, drops, same))) }
}
