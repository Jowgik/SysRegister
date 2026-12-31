//! A unit's mod of its kind (founder-rulings.md, 2026-11-16: "a unit can have it's own extension/ mod of kinds.", "as long as the
//! promises are kept, we can add/tighten/loosen", "yes. sealed", "all take mods. that's how devs are going to extend"). The good
//! case sits beside each refusal, so a refusal cannot pass for the wrong reason.

use base::id;
use unit::membership::{Count, Direction, Membership};
use unit::mods::{Change, Mod, Shifted, Shifts, shift_by};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf, Version};
use unit::transactions::{Effect, Transaction};
use support::failure::Failure;

/// The shift that adds, tightens and loosens as stated.
fn shifted(adds: bool, tightens: bool, loosens: bool) -> std::collections::BTreeSet<Change> {
    [(Change::Adds, adds), (Change::Tightens, tightens), (Change::Loosens, loosens)].into_iter().filter(|&(_, made)| made).fold(shift_by([]), |shift, (change, _)| shift.joined(shift_by([change])))
}

/// One node state and one member state, a node holding at most `top` members and a member in any number of nodes.
fn kind(top: usize, states: &[&str]) -> Result<Membership, Refusal> {
    let mut stating = Membership::stating(id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), Sensitivity::NotSensitive, unit::access::Access::Open, states, &["item"], Direction::Flat)?;
    for state in states {
        stating = stating.rule(state, "item", Count::at_most(top), Count::any())?;
    }
    stating.declared()
}

fn version<B: unit::shelf::Body>(body: B) -> Result<Version<B>, Refusal> {
    Shelf::<B>::of(id::issue()).declared("kind", body).map(|(_shelf, version)| version)
}

#[test]
fn correct_mod_of_a_membership_adds_tightens_or_loosens_and_the_engine_reads_which() -> Result<(), Failure> {
    let bases = kind(4, &["open"])?;
    let base = version(bases.clone())?;
    let shift = |body: Membership| -> Result<_, Failure> { Ok(Mod::of(&base, body)?.shift(&base)?) };
    let same = bases.shift(&bases);
    let tighter = shift(kind(2, &["open"])?)?;
    let looser = shift(kind(9, &["open"])?)?;
    let added = shift(kind(4, &["open", "shut"])?)?;
    let none = same.is_none();
    let got = (same, tighter, looser, added);
    let want = (shifted(false, false, false), shifted(false, true, false), shifted(false, false, true), shifted(true, false, false));
    if got == want && none { Ok(()) } else { Err(Failure::unequal("same, tighter, looser, added", &want, &got)) }
}

#[test]
fn correct_mod_of_a_membership_that_declares_pair_uniqueness_tightens_and_one_that_drops_it_loosens() -> Result<(), Failure> {
    let plain = version(kind(4, &["open"])?)?;
    let paired = version(kind(4, &["open"])?.pairs_once())?;
    let tighter = Mod::of(&plain, kind(4, &["open"])?.pairs_once())?.shift(&plain)?;
    let looser = Mod::of(&paired, kind(4, &["open"])?)?.shift(&paired)?;
    if tighter == shifted(false, true, false) && looser == shifted(false, false, true) { Ok(()) } else { Err(Failure::unequal("pair uniqueness declared, then dropped", "tightens, then loosens", &(tighter, looser))) }
}

#[test]
fn correct_mod_of_a_transaction_that_allows_fewer_effects_tightens_and_more_loosens() -> Result<(), Failure> {
    let base = version(Transaction::allowing(&[Effect::Value, Effect::Fact], &[])?)?;
    let fewer = Mod::of(&base, Transaction::allowing(&[Effect::Value], &[])?)?.shift(&base)?;
    let more = Mod::of(&base, Transaction::allowing(&[Effect::Value, Effect::Fact, Effect::Membership], &[])?)?.shift(&base)?;
    if fewer == shifted(false, true, false) && more == shifted(false, false, true) { Ok(()) } else { Err(Failure::unequal("fewer effects, then more", "tightens, then loosens", &(fewer, more))) }
}

#[test]
fn correct_mod_is_judged_only_against_the_kind_and_version_it_modifies_jg1249() -> Result<(), Failure> {
    let base = version(kind(4, &["open"])?)?;
    let other = Shelf::<Membership>::of(id::issue()).declared("another", kind(4, &["open"])?).map(|(_shelf, version)| version)?;
    let modded = Mod::of(&base, kind(2, &["open"])?)?;
    let got = (modded.shift(&base).is_ok(), modded.shift(&other).err());
    let want = (true, Some(Refusal::ModKindWrong));
    if got == want { Ok(()) } else { Err(Failure::unequal("a mod judged against its own kind, then another", &want, &got)) }
}

#[test]
fn correct_mod_is_made_for_every_class_of_kind_and_realizes_a_unit_of_the_kind_it_modifies() -> Result<(), Failure> {
    let entity = Entity::new(id::issue(), "open", Sensitivity::NotSensitive, unit::access::Access::Open)?;
    let base = version(entity.clone())?;
    let modded = Mod::of(&base, entity.with(id::issue(), Sensitivity::NotSensitive)?)?;
    // `Mod::realize` is gone from the source: a unit is realized only by its kind version (`Version::realize`, the one door), so the
    // unit is realized by the version the mod modifies and must carry the mod's kind and version.
    let unit = base.realize(7_u8);
    let transaction = version(Transaction::allowing(&[Effect::Fact], &[])?)?;
    let classes = (modded.class(), Mod::of(&transaction, Transaction::allowing(&[Effect::Fact, Effect::Value], &[])?)?.class());
    if unit.kind() == "kind" && unit.version() == 1 && (unit.kind(), unit.version()) == (modded.kind(), modded.version()) && classes == (Class::Entity, Class::Transaction) { Ok(()) } else { Err(Failure::unequal("the unit's kind and version, the mod's, and the classes of the two mods", &("kind", 1, "kind", 1, Class::Entity, Class::Transaction), &(unit.kind(), unit.version(), modded.kind(), modded.version(), classes))) }
}

#[test]
fn ssot_mod_is_read_back_from_what_the_act_declared() -> Result<(), Failure> {
    let base = version(kind(4, &["open"])?)?;
    let modded = Mod::of(&base, kind(2, &["open"])?)?;
    let back = Mod::<Membership>::stored(modded.class().number(), modded.kind(), modded.version(), &modded.encoded())?;
    let wrong_class = Mod::<Membership>::stored(Class::Transaction.number(), modded.kind(), modded.version(), &modded.encoded());
    if back == modded && wrong_class == Err(Refusal::ClassMismatch) { Ok(()) } else { Err(Failure::unequal("the mod read back, and read as another class", &(modded, Refusal::ClassMismatch), &(back, wrong_class))) }
}

#[test]
fn deterministic_mod_the_same_modification_encodes_to_the_same_body() -> Result<(), Failure> {
    let base = version(kind(4, &["open"])?)?;
    let (first, second) = (Mod::of(&base, kind(2, &["open"])?)?, Mod::of(&base, kind(2, &["open"])?)?);
    if first.encoded() == second.encoded() && first == second { Ok(()) } else { Err(Failure::unequal("two equal mods", &first, &second)) }
}
