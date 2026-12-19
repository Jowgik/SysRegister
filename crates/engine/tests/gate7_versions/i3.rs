//! Item 3: a unit's mod may add, tighten or loosen, judged against every block that contains the unit (design.md 4.7 and glossary.md,
//! Mod; founder-rulings.md#atoms-and-units, 2026-11-16: "as long as the promises are kept, we can add/tighten/loosen", "yes. sealed";
//! 2026-11-18: "how can a block have issues?"). A mod is `unit::mods::Mod`; its judgment against a block is the seam
//! `Standing::blocks_containing` (crates/engine/src/kind_rules/act_plan.rs). The checks below say what holds of a mod as data and what
//! the engine does with one; a bar with no engine path to a mod has no test and is marked so in docs/runs/2026-11-18/gate7-versions.md.

use crate::common::shown;
use crate::programs::all;
use base::fact::Fact;
use base::id::Uuid;
use engine::kind_rules::act_plan::{AssertedBy, Blocks, InMeasure, Pinning, Standing, Stated};
use engine::kind_rules::judge::Judged;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use unit::membership::{Count, Direction, Membership};
use unit::mods::{Mod, Shifted, Shifts, shift_by};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf, Version};
use unit::transactions::{Effect, Transaction};

/// A node kind of the states `states`, each holding at most `top` members of `item`.
fn kind(top: usize, states: &[&str]) -> Result<Membership, String> {
    let mut stating = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01), Sensitivity::NotSensitive, unit::access::Access::Open, states, &["item"], Direction::Flat).map_err(shown)?;
    for state in states {
        stating = stating.rule(state, "item", Count::at_most(top), Count::any()).map_err(shown)?;
    }
    stating.declared().map_err(shown)
}

/// Version 1 of a kind of any class.
fn version<B: unit::shelf::Body + Clone>(body: B) -> Result<Version<B>, String> {
    Shelf::<B>::of(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c02)).declared("kind", body).map(|(_shelf, held)| held).map_err(shown)
}

/// What a mod of the membership kind `body` does to `base`: the kind's own reading of the body, so the same body reads `none()`
/// rather than the `ChangesNothing` refusal `Mod::of` gives a made mod.
fn shift(base: &Version<Membership>, body: Membership) -> Result<std::collections::BTreeSet<unit::mods::Change>, String> {
    Ok(body.shift(base.body()))
}

/// A standing that says one block contains every unit, so the judge's seam is asked and its answer read.
#[derive(Debug)]
struct OneBlock {
    block: Uuid,
}

impl Standing for OneBlock {
    fn fact(&self, _unit: Uuid, _attribute: Uuid) -> Stated {
        Stated::NeverStated
    }

    fn facts_of(&self, _unit: Uuid) -> Vec<Fact> {
        Vec::new()
    }

    fn pin_of(&self, _unit: Uuid) -> Pinning {
        Pinning::UnknownUnit
    }

    fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        BTreeMap::new()
    }

    fn units_pinned(&self, _kind: &str) -> Vec<Uuid> {
        Vec::new()
    }

    fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
        BTreeSet::new()
    }

    fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
        AssertedBy::NeverStated
    }

    fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
        InMeasure::NeverOpened
    }

    fn blocks_containing(&self, _unit: Uuid) -> Blocks {
        Blocks::Containing(vec![self.block])
    }
}

#[test]
fn correct_i3_a_mod_of_a_node_kind_or_a_transaction_kind_adds_tightens_or_loosens_and_the_engine_reads_which() -> Result<(), String> {
    let base = version(kind(4, &["open"])?)?;
    let same = shift(&base, kind(4, &["open"])?)?;
    let tighter = shift(&base, kind(2, &["open"])?)?;
    let looser = shift(&base, kind(9, &["open"])?)?;
    let added = shift(&base, kind(4, &["open", "shut"])?)?;
    let paired = shift(&base, kind(4, &["open"])?.pairs_once())?;
    let apart = shift(&version(kind(4, &["open"])?.pairs_once())?, kind(4, &["open"])?)?;
    let mixed = {
        let two_states = version(kind(4, &["open", "shut"])?)?;
        let tight_one = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "shut"], &["item"], Direction::Flat)
            .and_then(|stating| stating.rule("open", "item", Count::at_most(2), Count::any()))
            .and_then(|stating| stating.rule("shut", "item", Count::at_most(9), Count::any()))
            .and_then(unit::membership::Stating::declared)
            .map_err(shown)?;
        shift(&two_states, tight_one)?
    };
    let before = version(Transaction::allowing(&[Effect::Value, Effect::Fact], &[]).map_err(shown)?)?;
    let fewer = Mod::of(&before, Transaction::allowing(&[Effect::Value], &[]).map_err(shown)?).map_err(shown)?.shift(&before).map_err(shown)?;
    let more = Mod::of(&before, Transaction::allowing(&[Effect::Value, Effect::Fact, Effect::Membership], &[]).map_err(shown)?).map_err(shown)?.shift(&before).map_err(shown)?;
    let other = Shelf::<Membership>::of(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c02)).declared("another", kind(4, &["open"])?).map(|(_shelf, held)| held).map_err(shown)?;
    let wrong = Mod::of(&base, kind(2, &["open"])?).map_err(shown)?.shift(&other).err();
    println!("[correct_i3] node kind: same {same:?}, tighter {tighter:?}, looser {looser:?}, a state added {added:?}, pair uniqueness declared {paired:?} and dropped {apart:?}, one count tighter and another looser {mixed:?}; transaction kind: fewer effects {fewer:?}, more {more:?}; against another kind {wrong:?}");
    let want = (shift_by([]), shift_by([unit::mods::Change::Tightens]), shift_by([unit::mods::Change::Loosens]), shift_by([unit::mods::Change::Adds]), shift_by([unit::mods::Change::Tightens]), shift_by([unit::mods::Change::Loosens]), shift_by([unit::mods::Change::Tightens, unit::mods::Change::Loosens]));
    if (same, tighter, looser, added, paired, apart, mixed) == want && fewer == shift_by([unit::mods::Change::Tightens]) && more == shift_by([unit::mods::Change::Loosens]) && wrong == Some(Refusal::ModKindWrong) { Ok(()) } else { Err(String::from("a mod's shift is not the one the bodies give")) }
}

#[test]
fn correct_i3_a_mod_of_an_entity_kind_an_agent_kind_or_an_operation_kind_reports_what_it_does() -> Result<(), String> {
    all(
        "i3_every_class",
        &[
            ("own", "mod-of-a-transaction-reports-its-shift-compiles.rs"),
            ("own", "mod-of-an-entity-reports-its-shift-compiles.rs"),
            ("own", "mod-of-an-agent-reports-its-shift-compiles.rs"),
            ("own", "mod-of-an-operation-reports-its-shift-compiles.rs"),
        ],
    )
    .map_err(|failure| format!("design.md 4.7 and the glossary give every level above the atoms a mod, and `Mod` says it is made for every class of kind (Entity, Membership, Operation, Transaction); `Shifts` is implemented for Membership and Transaction only, so the other classes have no way to tell add, tighten or loosen (finding 3): {failure}"))
}

#[test]
fn correct_i3_the_engine_judges_a_units_mod_against_every_block_that_contains_the_unit() -> Result<(), String> {
    // A unit's mod is judged by `Judged::of`, which asks the standing for the blocks that contain the unit: a tightened count
    // against the kind version it modifies, and the block the standing names is the block the judgment holds.
    let base = version(kind(4, &["open"])?)?;
    let made = Mod::of(&base, kind(2, &["open"])?).map_err(shown)?;
    let block = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c03);
    let judged = Judged::of(&made, &base, Uuid::from_u128(7), &OneBlock { block }).map_err(shown)?;
    println!("[correct_i3] a mod judged against the blocks its standing names: {judged:?}");
    if judged.blocks() == &Blocks::Containing(vec![block]) && judged.shift() == &shift_by([unit::mods::Change::Tightens]) {
        Ok(())
    } else {
        Err(format!("the judge gave {judged:?}, want the block {block} and a tightened count"))
    }
}

#[test]
fn deterministic_i3_the_same_mod_encodes_to_the_same_body_twenty_times_and_reads_back_equal() -> Result<(), String> {
    let base = version(kind(4, &["open"])?)?;
    let first = Mod::of(&base, kind(2, &["open"])?).map_err(shown)?;
    for _repeat in 0..20_usize {
        let again = Mod::of(&base, kind(2, &["open"])?).map_err(shown)?;
        let back = Mod::<Membership>::stored(again.class().number(), again.kind(), again.version(), &again.encoded()).map_err(shown)?;
        if again.encoded() != first.encoded() || again != first || back != first {
            return Err(String::from("equal mods encoded or read back differently"));
        }
    }
    let wrong_class = Mod::<Membership>::stored(Class::Transaction.number(), first.kind(), first.version(), &first.encoded());
    println!("[deterministic_i3] 20 makings of one mod: one body of {} bytes, each read back equal; read back as another class: {:?}; data level only, no act carries a mod", first.encoded().len(), wrong_class.as_ref().err());
    if wrong_class.err() == Some(Refusal::ClassMismatch) { Ok(()) } else { Err(String::from("a body read back as another class was not refused")) }
}

#[test]
fn ssot_i3_a_mod_is_one_encoded_body_and_what_is_read_back_is_the_mod_and_nothing_else() -> Result<(), String> {
    let base = version(kind(4, &["open"])?)?;
    let modded = Mod::of(&base, kind(2, &["open"])?).map_err(shown)?;
    let held = (modded.kind().to_owned(), modded.version(), modded.class(), modded.encoded());
    let back = Mod::<Membership>::stored(held.2.number(), &held.0, held.1, &held.3).map_err(shown)?;
    let rebuilt = (back.kind().to_owned(), back.version(), back.class(), back.encoded());
    let the_body = modded.body().clone() == back.body().clone();
    println!("[ssot_i3] the mod of ({}, {}) read back from its one encoded body of {} bytes equals the mod: {the_body}; data level only, no act carries a mod", held.0, held.1, held.3.len());
    if held == rebuilt && the_body && back == modded { Ok(()) } else { Err(String::from("the mod read back differs from the mod made")) }
}

#[test]
fn compile_proof_i3_a_mod_is_made_from_the_version_it_modifies_and_its_body_is_read_only() -> Result<(), String> {
    all(
        "i3",
        &[
            ("unit", "kind-mod-without-its-constructor.rs"),
            ("unit", "kind-mod-of-its-kind-compiles.rs"),
            ("own", "mod-body-is-set-by-a-caller.rs"),
            ("own", "mod-body-is-read-by-its-getter-compiles.rs"),
            ("own", "shift-is-made-by-its-constructor.rs"),
        ],
    )
}

#[test]
fn load_i3_ten_thousand_mods_are_made_and_read_for_what_they_do() -> Result<(), String> {
    let base = version(kind(4, &["open"])?)?;
    let began = Instant::now();
    let mut tighter = 0_usize;
    for count in 0..10_000_usize {
        let top = if count % 2 == 0 { 2 } else { 9 };
        if Mod::of(&base, kind(top, &["open"])?).map_err(shown)?.shift(&base).map_err(shown)?.does(unit::mods::Change::Tightens) {
            tighter = tighter.saturating_add(1);
        }
    }
    let ms = began.elapsed().as_millis();
    println!("[load_i3] 10000 mods made and read for their shift in {ms} ms, {tighter} of them tightening; data level only");
    println!("[load_i3] local figure only; no engine path carries a mod, so the load bar's engine size is not measurable");
    Ok(())
}
