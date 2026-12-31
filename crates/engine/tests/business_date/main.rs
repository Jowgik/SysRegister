//! The business-date as-of read (docs/design/business-date.md, "The tests and the bars"; founder-rulings.md, 2026-11-29, "D1",
//! "C1", "A confirmed"): the selection of the version in force at a business date, the head at the date, the proof in the block
//! that sealed the version, the absence case and the state the chain prefix rebuilds, each through the engine's pure functions
//! (`engine::read`). The tests that need a wall and its database (the read door's grant, the anchored heads, isolation, replay,
//! concurrency, immutability, load and speed) are not here. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`, and each refusal is held beside its good case.

use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as ReadMark;
use engine::kind_rules::kinds::Held;
use engine::read::{dates_in_force, head_at, in_force, marker, Claim, Commit, State, Stood};
use engine::refusal::Refusal;
use record::fact::{FactRow, Stance};
use record::state::VersionRow;
use record::value::HoldingRow;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::table::Table;
use seal::tip::Tip;
use seal::tree::{Proof, Tree};
use seal::verify::{Chain, Intact, Verdict};
use seal::written::Written;
use support::failure::Failure;
use unit::access::Access;
use unit::records::{BusinessDate, Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

/// A wall's chain found intact, block `n + 1` sealing `leaves[n]` alone in its versions table.
fn chain(leaves: &[[u8; 32]]) -> Result<(Uuid, Intact), Failure> {
    let wall = id::issue();
    let mut tip = Tip::new(wall);
    let mut stored = Vec::new();
    for leaf in leaves {
        let (block, next) = tip.seal(&Written::of(Table::UnitVersions, Leaves::of(*leaf, Vec::new())), [0_u8; 32])?;
        stored.push(block.stored());
        tip = next;
    }
    match Chain::of(wall, stored).intact(&Publication::Nothing)? {
        Verdict::Intact(intact) => Ok((wall, intact)),
        Verdict::Tampered(report) => Err(Failure::unequal("the verdict on an untouched chain", &"intact", &report)),
    }
}

/// The proof of a leaf alone in its block's versions table.
fn proof_of(leaf: [u8; 32]) -> Result<Proof, Failure> {
    Ok(Tree::build(&Leaves::of(leaf, Vec::new()))?.proof(0)?)
}

fn version(wall: Uuid, unit: Uuid, number: i64, at: i64, leaf: [u8; 32]) -> Result<VersionRow<ReadMark>, Failure> {
    Ok(VersionRow::stored(wall, unit, number, id::issue(), at, leaf)?)
}

fn time(at: i64) -> Result<FactValue, Failure> {
    Ok(FactValue::time(at)?)
}

/// A fact as `version` carries it, at `line`.
fn fact_on(version: &VersionRow<ReadMark>, line: i64, attribute: Uuid, value: FactValue, stance: Stance) -> Result<FactRow<ReadMark>, Failure> {
    Ok(FactRow::stored(version.wall(), version.unit(), version.tx(), line, attribute, value, stance)?)
}

/// The version number `in_force` chooses at `at`, none for the absence.
fn chosen_at(marked: Uuid, versions: &[VersionRow<ReadMark>], facts: &[FactRow<ReadMark>], at: i64) -> Result<Option<i64>, Failure> {
    let dated = dates_in_force(marked, versions, facts)?;
    Ok(in_force(&dated, at).map(|chosen| chosen.version().version()))
}

/// An entity kind version whose facts are `state` and `date`, marking `date` as its business date when `marked` says so.
fn entity(state: Uuid, date: Uuid, marked: bool) -> Result<Held, Failure> {
    let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.with(date, Sensitivity::NotSensitive)?;
    let body = if marked { body.mark_business_date(date)? } else { body };
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("invoice", body)?;
    Ok(Held::Entity(version))
}

#[test]
fn correct_a_version_at_the_business_date_is_read_and_one_after_it_is_invisible() -> Result<(), Failure> {
    let (wall, chain) = chain(&[[1_u8; 32], [2_u8; 32], [3_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?, version(wall, unit, 3, 201, [3_u8; 32])?];
    let facts = [
        fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?,
        fact_on(&versions[1], 1, marked, time(200)?, Stance::Assert)?,
        fact_on(&versions[2], 1, marked, time(201)?, Stance::Assert)?,
    ];
    let committed = [Commit::of(1, 100), Commit::of(2, 200), Commit::of(3, 201)];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 200).ok_or_else(|| Failure::missing("version read as of 200", &versions))?;
    if chosen.version().version() != 2 {
        return Err(Failure::unequal("the version as of 200, version 3 committed at 201 invisible", &2, &chosen.version().version()));
    }
    let proof = proof_of([2_u8; 32])?;
    let stood = Stood::on(&chain, committed, chosen, Claim::of(2, Table::UnitVersions, &proof))?;
    if stood.version().version() != 2 || stood.head().sequence() != 2 {
        return Err(Failure::unequal("the version and the head as of 200", &(2, 2), &(stood.version().version(), stood.head().sequence())));
    }
    let after = chosen_at(marked, &versions, &facts, 201)?;
    if after != Some(3) {
        return Err(Failure::unequal("the version as of 201", &Some(3), &after));
    }
    Ok(())
}

#[test]
fn correct_a_version_dated_after_the_business_date_is_not_in_force() -> Result<(), Failure> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 150, [2_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?, fact_on(&versions[1], 1, marked, time(300)?, Stance::Assert)?];
    let at_two_hundred = chosen_at(marked, &versions, &facts, 200)?;
    if at_two_hundred != Some(1) {
        return Err(Failure::unequal("the version as of 200, version 2 dated 300", &Some(1), &at_two_hundred));
    }
    let at_three_hundred = chosen_at(marked, &versions, &facts, 300)?;
    if at_three_hundred != Some(2) {
        return Err(Failure::unequal("the version as of 300, dated 300", &Some(2), &at_three_hundred));
    }
    Ok(())
}

#[test]
fn correct_a_backdated_fact_committed_before_the_date_is_read_and_after_it_is_invisible() -> Result<(), Failure> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?, fact_on(&versions[1], 1, marked, time(50)?, Stance::Assert)?];
    let before_commit = chosen_at(marked, &versions, &facts, 150)?;
    if before_commit != Some(1) {
        return Err(Failure::unequal("the version as of 150, the backdated one committed at 200 invisible", &Some(1), &before_commit));
    }
    let at_commit = chosen_at(marked, &versions, &facts, 200)?;
    if at_commit != Some(2) {
        return Err(Failure::unequal("the version as of 200, the backdated one", &Some(2), &at_commit));
    }
    Ok(())
}

#[test]
fn correct_a_date_with_no_head_is_refused_jg810() -> Result<(), Failure> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| Failure::missing("version read as of 100", &marked))?;
    let proof = proof_of(leaf)?;
    let none: [Commit; 0] = [];
    let refused = Stood::on(&chain, none, chosen.clone(), Claim::of(1, Table::UnitVersions, &proof));
    if refused.as_ref().err() != Some(&Refusal::NoHeadAtDate) {
        return Err(Failure::unrefused(&Refusal::NoHeadAtDate, &refused));
    }
    if let Some(head) = head_at([Commit::of(1, 100)], 50) {
        return Err(Failure::unequal("the head before the wall's first block", &"none", &head));
    }
    let _good = Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof))?;
    Ok(())
}

#[test]
fn correct_a_kind_with_no_business_date_is_refused_jg812() -> Result<(), Failure> {
    let (state, date) = (id::issue(), id::issue());
    let unmarked = marker(&entity(state, date, false)?);
    if unmarked != BusinessDate::Unmarked {
        return Err(Failure::unequal("a kind that marks no date", &BusinessDate::Unmarked, &unmarked));
    }
    let marked = marker(&entity(state, date, true)?);
    if marked != BusinessDate::Marked(date) {
        return Err(Failure::unequal("a kind that marks its date", &BusinessDate::Marked(date), &marked));
    }
    Ok(())
}

#[test]
fn correct_a_marked_value_that_is_not_a_time_is_refused_jg811() -> Result<(), Failure> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?];
    let text = FactValue::text("the first of March")?;
    let not_a_time = [fact_on(&versions[0], 1, marked, text, Stance::Assert)?];
    let refused = dates_in_force(marked, &versions, &not_a_time);
    if refused.as_ref().err() != Some(&Refusal::BusinessDateNotTime) {
        return Err(Failure::unrefused(&Refusal::BusinessDateNotTime, &refused));
    }
    let a_time = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let _good = dates_in_force(marked, &versions, &a_time)?;
    Ok(())
}

#[test]
fn correct_a_second_business_date_is_refused_jg1455() -> Result<(), Failure> {
    let (state, first, second) = (id::issue(), id::issue(), id::issue());
    let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?
        .with(first, Sensitivity::NotSensitive)?
        .with(second, Sensitivity::NotSensitive)?
        .mark_business_date(first)?;
    let refused = body.clone().mark_business_date(second);
    if refused.as_ref().err() != Some(&unit::refusal::Refusal::BusinessDateRepeated) {
        return Err(Failure::unrefused(&unit::refusal::Refusal::BusinessDateRepeated, &refused));
    }
    if body.business_date() != BusinessDate::Marked(first) {
        return Err(Failure::unequal("the one marked business date", &BusinessDate::Marked(first), &body.business_date()));
    }
    Ok(())
}

#[test]
fn correct_no_version_at_the_date_answers_absence_and_not_a_refusal() -> Result<(), Failure> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 200, [1_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(200)?, Stance::Assert)?];
    let head = head_at([Commit::of(1, 100), Commit::of(2, 200)], 150);
    if head != Some(1) {
        return Err(Failure::unequal("the wall's head as of 150", &Some(1), &head));
    }
    let absent = chosen_at(marked, &versions, &facts, 150)?;
    if absent.is_some() {
        return Err(Failure::unequal("the version as of 150, a head and no version by then", &"none", &absent));
    }
    let present = chosen_at(marked, &versions, &facts, 200)?;
    if present != Some(1) {
        return Err(Failure::unequal("the version as of 200", &Some(1), &present));
    }
    Ok(())
}

#[test]
fn correct_the_head_at_the_date_is_the_block_at_or_before_it_and_never_the_tip() -> Result<(), Failure> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf, [2_u8; 32], [3_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let committed = [Commit::of(1, 100), Commit::of(2, 200), Commit::of(3, 300)];
    if head_at(committed.clone(), 250) != Some(2) {
        return Err(Failure::unequal("the head as of 250, not the tip 3", &Some(2), &head_at(committed, 250)));
    }
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 250).ok_or_else(|| Failure::missing("version read as of 250", &versions))?;
    let proof = proof_of(leaf)?;
    let stood = Stood::on(&chain, committed.clone(), chosen.clone(), Claim::of(1, Table::UnitVersions, &proof))?;
    if stood.head().sequence() != 2 {
        return Err(Failure::unequal("the head the proof is held under as of 250", &2, &stood.head().sequence()));
    }
    Ok(())
}

#[test]
fn correct_a_version_older_than_the_wall_head_is_proven_in_the_block_that_wrote_it() -> Result<(), Failure> {
    let (old, later) = ([1_u8; 32], [2_u8; 32]);
    let (wall, chain) = chain(&[old, later])?;
    let (unit, marked) = (id::issue(), id::issue());
    let committed = [Commit::of(1, 100), Commit::of(2, 200)];
    let versions = [version(wall, unit, 1, 100, old)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 200).ok_or_else(|| Failure::missing("version read as of 200", &versions))?;
    let proof = proof_of(old)?;
    let stood = Stood::on(&chain, committed.clone(), chosen.clone(), Claim::of(1, Table::UnitVersions, &proof))?;
    if stood.sealing().sequence() != 1 || stood.head().sequence() != 2 {
        return Err(Failure::unequal("the block that proves the version and the head", &(1, 2), &(stood.sealing().sequence(), stood.head().sequence())));
    }
    let refused = Stood::on(&chain, committed, chosen, Claim::of(2, Table::UnitVersions, &proof));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
        other => Err(Failure::unrefused(&seal::refusal::Refusal::ProofDoesNotReachRoot, &other)),
    }
}

#[test]
fn ssot_the_dated_state_is_the_rebuild_of_its_chain_prefix() -> Result<(), Failure> {
    let (wall, unit, marked, count, note, measure) = (id::issue(), id::issue(), id::issue(), id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?, version(wall, unit, 3, 300, [3_u8; 32])?];
    let note_value = FactValue::text("draft")?;
    let facts = [
        fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?,
        fact_on(&versions[0], 2, count, FactValue::number(1), Stance::Assert)?,
        fact_on(&versions[0], 3, note, note_value.clone(), Stance::Assert)?,
        fact_on(&versions[1], 1, count, FactValue::number(2), Stance::Assert)?,
        fact_on(&versions[1], 2, note, note_value, Stance::Retract)?,
        fact_on(&versions[2], 1, count, FactValue::number(3), Stance::Assert)?,
    ];
    let holding = |row: &VersionRow<ReadMark>, amount: i64, balance: i64| HoldingRow::stored(row.wall(), row.unit(), row.tx(), 1, measure, amount, balance);
    let holdings = [holding(&versions[0], 10, 10)?, holding(&versions[1], -3, 7)?, holding(&versions[2], 100, 107)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 250).ok_or_else(|| Failure::missing("version read as of 250", &versions))?;
    let state = State::rebuilt(&chosen, &versions, &facts, &holdings)?;
    let want_facts = std::collections::BTreeMap::from([(marked, time(100)?), (count, FactValue::number(2))]);
    if *state.facts() != want_facts {
        return Err(Failure::unequal("the facts at version 2, the note taken back", &want_facts, state.facts()));
    }
    let want_holdings = std::collections::BTreeMap::from([(measure, 7_i64)]);
    if *state.holdings() != want_holdings {
        return Err(Failure::unequal("the holdings at version 2, the net", &want_holdings, state.holdings()));
    }
    Ok(())
}

#[test]
fn enforced_a_version_the_block_does_not_include_is_refused() -> Result<(), Failure> {
    let (wall, built) = chain(&[[7_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [8_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| Failure::missing("version read as of 100", &marked))?;
    let refused = Stood::on(&built, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof_of([7_u8; 32])?));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => {}
        other => return Err(Failure::unrefused(&seal::refusal::Refusal::ProofDoesNotReachRoot, &other)),
    }
    let (good_wall, good_chain) = chain(&[[8_u8; 32]])?;
    let good_versions = [version(good_wall, unit, 1, 100, [8_u8; 32])?];
    let good_facts = [fact_on(&good_versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let good_dated = dates_in_force(marked, &good_versions, &good_facts)?;
    let good = in_force(&good_dated, 100).ok_or_else(|| Failure::missing("version read as of 100", &marked))?;
    let _stood = Stood::on(&good_chain, [Commit::of(1, 100)], good, Claim::of(1, Table::UnitVersions, &proof_of([8_u8; 32])?))?;
    Ok(())
}

#[test]
fn enforced_a_proof_of_another_size_or_table_is_refused() -> Result<(), Failure> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| Failure::missing("version read as of 100", &marked))?;
    let proof = proof_of(leaf)?;
    match Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::Actions, &proof)) {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofTableNotInBlock)) => {}
        other => return Err(Failure::unrefused(&seal::refusal::Refusal::ProofTableNotInBlock, &other)),
    }
    let wider = Tree::build(&Leaves::of(leaf, vec![[9_u8; 32]]))?.proof(0)?;
    match Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &wider)) {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofSizeNotTheBlocks)) => {}
        other => return Err(Failure::unrefused(&seal::refusal::Refusal::ProofSizeNotTheBlocks, &other)),
    }
    let _good = Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof))?;
    Ok(())
}

#[test]
fn connected_a_fact_offered_to_the_read_names_its_version_or_is_refused_jg316() -> Result<(), Failure> {
    let (wall, unit, other, marked) = (id::issue(), id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?];
    let own = fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?;
    let of_another_unit = FactRow::stored(wall, other, versions[0].tx(), 2, marked, time(100)?, Stance::Assert)?;
    let of_no_version = FactRow::stored(wall, unit, id::issue(), 2, marked, time(100)?, Stance::Assert)?;
    for (foreign, what) in [(of_another_unit, "a fact of another unit"), (of_no_version, "a fact of a transaction no version names")] {
        let refused = dates_in_force(marked, &versions, &[own.clone(), foreign]);
        if refused.as_ref().err() != Some(&Refusal::Record(record::refusal::Refusal::RowForeign)) {
            return Err(Failure::unrefused(&record::refusal::Refusal::RowForeign, &refused).within(what));
        }
    }
    let _good = dates_in_force(marked, &versions, &[own])?;
    Ok(())
}
