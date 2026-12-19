//! The business-date as-of read (docs/design/business-date.md, "The tests and the bars"; founder-rulings.md, 2026-11-29, "D1",
//! "C1", "A confirmed"): the selection of the version in force at a business date, the head at the date, the proof in the block
//! that sealed the version, the absence case and the state the chain prefix rebuilds, each through the engine's pure functions
//! (`engine::read`). The tests that need a wall and its database (the read door's grant, the anchored heads, isolation, replay,
//! concurrency, immutability, load and speed) are not here. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`, and each refusal is held beside its good case.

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
use unit::access::Access;
use unit::records::{BusinessDate, Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

fn shown<E: std::fmt::Debug>(failure: E) -> String {
    format!("{failure:?}")
}

/// A wall's chain found intact, block `n + 1` sealing `leaves[n]` alone in its versions table.
fn chain(leaves: &[[u8; 32]]) -> Result<(Uuid, Intact), String> {
    let wall = id::issue();
    let mut tip = Tip::new(wall);
    let mut stored = Vec::new();
    for leaf in leaves {
        let (block, next) = tip.seal(&Written::of(Table::UnitVersions, Leaves::of(*leaf, Vec::new())), [0_u8; 32]).map_err(shown)?;
        stored.push(block.stored());
        tip = next;
    }
    match Chain::of(wall, stored).intact(&Publication::Nothing).map_err(shown)? {
        Verdict::Intact(intact) => Ok((wall, intact)),
        Verdict::Tampered(report) => Err(format!("an untouched chain found tampered: {report:?}")),
    }
}

/// The proof of a leaf alone in its block's versions table.
fn proof_of(leaf: [u8; 32]) -> Result<Proof, String> {
    Tree::build(&Leaves::of(leaf, Vec::new())).and_then(|tree| tree.proof(0)).map_err(shown)
}

fn version(wall: Uuid, unit: Uuid, number: i64, at: i64, leaf: [u8; 32]) -> Result<VersionRow<ReadMark>, String> {
    VersionRow::stored(wall, unit, number, id::issue(), at, leaf).map_err(shown)
}

fn time(at: i64) -> Result<FactValue, String> {
    FactValue::time(at).map_err(shown)
}

/// A fact as `version` carries it, at `line`.
fn fact_on(version: &VersionRow<ReadMark>, line: i64, attribute: Uuid, value: FactValue, stance: Stance) -> Result<FactRow<ReadMark>, String> {
    FactRow::stored(version.wall(), version.unit(), version.tx(), line, attribute, value, stance).map_err(shown)
}

/// The version number `in_force` chooses at `at`, none for the absence.
fn chosen_at(marked: Uuid, versions: &[VersionRow<ReadMark>], facts: &[FactRow<ReadMark>], at: i64) -> Result<Option<i64>, String> {
    let dated = dates_in_force(marked, versions, facts).map_err(shown)?;
    Ok(in_force(&dated, at).map(|chosen| chosen.version().version()))
}

/// An entity kind version whose facts are `state` and `date`, marking `date` as its business date when `marked` says so.
fn entity(state: Uuid, date: Uuid, marked: bool) -> Result<Held, String> {
    let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(date, Sensitivity::NotSensitive).map_err(shown)?;
    let body = if marked { body.mark_business_date(date).map_err(shown)? } else { body };
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("invoice", body).map_err(shown)?;
    Ok(Held::Entity(version))
}

#[test]
fn correct_a_version_at_the_business_date_is_read_and_one_after_it_is_invisible() -> Result<(), String> {
    let (wall, chain) = chain(&[[1_u8; 32], [2_u8; 32], [3_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?, version(wall, unit, 3, 201, [3_u8; 32])?];
    let facts = [
        fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?,
        fact_on(&versions[1], 1, marked, time(200)?, Stance::Assert)?,
        fact_on(&versions[2], 1, marked, time(201)?, Stance::Assert)?,
    ];
    let committed = [Commit::of(1, 100), Commit::of(2, 200), Commit::of(3, 201)];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 200).ok_or_else(|| String::from("as of 200 no version was read"))?;
    if chosen.version().version() != 2 {
        return Err(format!("as of 200 want version 2, and version 3 committed at 201 invisible, got {}", chosen.version().version()));
    }
    let proof = proof_of([2_u8; 32])?;
    let stood = Stood::on(&chain, committed, chosen, Claim::of(2, Table::UnitVersions, &proof)).map_err(shown)?;
    if stood.version().version() != 2 || stood.head().sequence() != 2 {
        return Err(format!("as of 200 want version 2 under head 2, got version {} under head {}", stood.version().version(), stood.head().sequence()));
    }
    let after = chosen_at(marked, &versions, &facts, 201)?;
    if after != Some(3) {
        return Err(format!("as of 201 want version 3, got {after:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_version_dated_after_the_business_date_is_not_in_force() -> Result<(), String> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 150, [2_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?, fact_on(&versions[1], 1, marked, time(300)?, Stance::Assert)?];
    let at_two_hundred = chosen_at(marked, &versions, &facts, 200)?;
    if at_two_hundred != Some(1) {
        return Err(format!("as of 200 version 2 is dated 300: want version 1, got {at_two_hundred:?}"));
    }
    let at_three_hundred = chosen_at(marked, &versions, &facts, 300)?;
    if at_three_hundred != Some(2) {
        return Err(format!("as of 300 want version 2, dated 300, got {at_three_hundred:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_backdated_fact_committed_before_the_date_is_read_and_after_it_is_invisible() -> Result<(), String> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?, fact_on(&versions[1], 1, marked, time(50)?, Stance::Assert)?];
    let before_commit = chosen_at(marked, &versions, &facts, 150)?;
    if before_commit != Some(1) {
        return Err(format!("as of 150 the backdated version 2, committed at 200, is invisible: want version 1, got {before_commit:?}"));
    }
    let at_commit = chosen_at(marked, &versions, &facts, 200)?;
    if at_commit != Some(2) {
        return Err(format!("as of 200 the backdated version 2 is read: want version 2, got {at_commit:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_date_with_no_head_is_refused_jg810() -> Result<(), String> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| String::from("as of 100 no version was read"))?;
    let proof = proof_of(leaf)?;
    let none: [Commit; 0] = [];
    let refused = Stood::on(&chain, none, chosen.clone(), Claim::of(1, Table::UnitVersions, &proof));
    if refused.as_ref().err() != Some(&Refusal::NoHeadAtDate) {
        return Err(format!("no block committed at or before the date: want NoHeadAtDate, got {refused:?}"));
    }
    if head_at([Commit::of(1, 100)], 50).is_some() {
        return Err(String::from("a head was found before the wall's first block"));
    }
    let _good = Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof)).map_err(shown)?;
    Ok(())
}

#[test]
fn correct_a_kind_with_no_business_date_is_refused_jg812() -> Result<(), String> {
    let (state, date) = (id::issue(), id::issue());
    let unmarked = marker(&entity(state, date, false)?);
    if unmarked != BusinessDate::Unmarked {
        return Err(format!("a kind that marks no date: want Unmarked, got {unmarked:?}"));
    }
    let marked = marker(&entity(state, date, true)?);
    if marked != BusinessDate::Marked(date) {
        return Err(format!("a kind that marks its date: want Marked, got {marked:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_marked_value_that_is_not_a_time_is_refused_jg811() -> Result<(), String> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?];
    let text = FactValue::text("the first of March").map_err(shown)?;
    let not_a_time = [fact_on(&versions[0], 1, marked, text, Stance::Assert)?];
    let refused = dates_in_force(marked, &versions, &not_a_time);
    if refused.as_ref().err() != Some(&Refusal::BusinessDateNotTime) {
        return Err(format!("a marked value that is no time: want BusinessDateNotTime, got {refused:?}"));
    }
    let a_time = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let _good = dates_in_force(marked, &versions, &a_time).map_err(shown)?;
    Ok(())
}

#[test]
fn correct_a_second_business_date_is_refused_jg1455() -> Result<(), String> {
    let (state, first, second) = (id::issue(), id::issue(), id::issue());
    let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)
        .map_err(shown)?
        .with(first, Sensitivity::NotSensitive)
        .map_err(shown)?
        .with(second, Sensitivity::NotSensitive)
        .map_err(shown)?
        .mark_business_date(first)
        .map_err(shown)?;
    let refused = body.clone().mark_business_date(second);
    if refused.as_ref().err() != Some(&unit::refusal::Refusal::BusinessDateRepeated) {
        return Err(format!("a second business date: want BusinessDateRepeated, got {:?}", refused.err()));
    }
    if body.business_date() != BusinessDate::Marked(first) {
        return Err(String::from("the one marked business date is not held"));
    }
    Ok(())
}

#[test]
fn correct_no_version_at_the_date_answers_absence_and_not_a_refusal() -> Result<(), String> {
    let (wall, unit, marked) = (id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 200, [1_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(200)?, Stance::Assert)?];
    if head_at([Commit::of(1, 100), Commit::of(2, 200)], 150) != Some(1) {
        return Err(String::from("as of 150 the wall's head is block 1"));
    }
    let absent = chosen_at(marked, &versions, &facts, 150)?;
    if absent.is_some() {
        return Err(format!("a head at 150 and no version by then: want the absence, got {absent:?}"));
    }
    let present = chosen_at(marked, &versions, &facts, 200)?;
    if present != Some(1) {
        return Err(format!("as of 200 want version 1, got {present:?}"));
    }
    Ok(())
}

#[test]
fn correct_the_head_at_the_date_is_the_block_at_or_before_it_and_never_the_tip() -> Result<(), String> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf, [2_u8; 32], [3_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let committed = [Commit::of(1, 100), Commit::of(2, 200), Commit::of(3, 300)];
    if head_at(committed.clone(), 250) != Some(2) {
        return Err(format!("as of 250 want head 2, not the tip 3, got {:?}", head_at(committed, 250)));
    }
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 250).ok_or_else(|| String::from("as of 250 no version was read"))?;
    let proof = proof_of(leaf)?;
    let stood = Stood::on(&chain, committed.clone(), chosen.clone(), Claim::of(1, Table::UnitVersions, &proof)).map_err(shown)?;
    if stood.head().sequence() != 2 {
        return Err(format!("as of 250 the proof is held under head 2, got {}", stood.head().sequence()));
    }
    Ok(())
}

#[test]
fn correct_a_version_older_than_the_wall_head_is_proven_in_the_block_that_wrote_it() -> Result<(), String> {
    let (old, later) = ([1_u8; 32], [2_u8; 32]);
    let (wall, chain) = chain(&[old, later])?;
    let (unit, marked) = (id::issue(), id::issue());
    let committed = [Commit::of(1, 100), Commit::of(2, 200)];
    let versions = [version(wall, unit, 1, 100, old)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 200).ok_or_else(|| String::from("as of 200 no version was read"))?;
    let proof = proof_of(old)?;
    let stood = Stood::on(&chain, committed.clone(), chosen.clone(), Claim::of(1, Table::UnitVersions, &proof)).map_err(shown)?;
    if stood.sealing().sequence() != 1 || stood.head().sequence() != 2 {
        return Err(format!("want the version proven in block 1 under head 2, got block {} under head {}", stood.sealing().sequence(), stood.head().sequence()));
    }
    let refused = Stood::on(&chain, committed, chosen, Claim::of(2, Table::UnitVersions, &proof));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
        other => Err(format!("the version proven against the head's block, which did not write it: want ProofDoesNotReachRoot, got {other:?}")),
    }
}

#[test]
fn ssot_the_dated_state_is_the_rebuild_of_its_chain_prefix() -> Result<(), String> {
    let (wall, unit, marked, count, note, measure) = (id::issue(), id::issue(), id::issue(), id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?, version(wall, unit, 2, 200, [2_u8; 32])?, version(wall, unit, 3, 300, [3_u8; 32])?];
    let note_value = FactValue::text("draft").map_err(shown)?;
    let facts = [
        fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?,
        fact_on(&versions[0], 2, count, FactValue::number(1), Stance::Assert)?,
        fact_on(&versions[0], 3, note, note_value.clone(), Stance::Assert)?,
        fact_on(&versions[1], 1, count, FactValue::number(2), Stance::Assert)?,
        fact_on(&versions[1], 2, note, note_value, Stance::Retract)?,
        fact_on(&versions[2], 1, count, FactValue::number(3), Stance::Assert)?,
    ];
    let holding = |row: &VersionRow<ReadMark>, amount: i64, balance: i64| HoldingRow::stored(row.wall(), row.unit(), row.tx(), 1, measure, amount, balance).map_err(shown);
    let holdings = [holding(&versions[0], 10, 10)?, holding(&versions[1], -3, 7)?, holding(&versions[2], 100, 107)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 250).ok_or_else(|| String::from("as of 250 no version was read"))?;
    let state = State::rebuilt(&chosen, &versions, &facts, &holdings).map_err(shown)?;
    let want_facts = std::collections::BTreeMap::from([(marked, time(100)?), (count, FactValue::number(2))]);
    if *state.facts() != want_facts {
        return Err(format!("the facts at version 2: want the date and the count 2, the note taken back, got {:?}", state.facts()));
    }
    let want_holdings = std::collections::BTreeMap::from([(measure, 7_i64)]);
    if *state.holdings() != want_holdings {
        return Err(format!("the holdings at version 2: want the net 7, got {:?}", state.holdings()));
    }
    Ok(())
}

#[test]
fn enforced_a_version_the_block_does_not_include_is_refused() -> Result<(), String> {
    let (wall, built) = chain(&[[7_u8; 32]])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [8_u8; 32])?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| String::from("as of 100 no version was read"))?;
    let refused = Stood::on(&built, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof_of([7_u8; 32])?));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => {}
        other => return Err(format!("a version the block did not write: want ProofDoesNotReachRoot, got {other:?}")),
    }
    let (good_wall, good_chain) = chain(&[[8_u8; 32]])?;
    let good_versions = [version(good_wall, unit, 1, 100, [8_u8; 32])?];
    let good_facts = [fact_on(&good_versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let good_dated = dates_in_force(marked, &good_versions, &good_facts).map_err(shown)?;
    let good = in_force(&good_dated, 100).ok_or_else(|| String::from("as of 100 no version was read"))?;
    let _stood = Stood::on(&good_chain, [Commit::of(1, 100)], good, Claim::of(1, Table::UnitVersions, &proof_of([8_u8; 32])?)).map_err(shown)?;
    Ok(())
}

#[test]
fn enforced_a_proof_of_another_size_or_table_is_refused() -> Result<(), String> {
    let leaf = [1_u8; 32];
    let (wall, chain) = chain(&[leaf])?;
    let (unit, marked) = (id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, leaf)?];
    let facts = [fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?];
    let dated = dates_in_force(marked, &versions, &facts).map_err(shown)?;
    let chosen = in_force(&dated, 100).ok_or_else(|| String::from("as of 100 no version was read"))?;
    let proof = proof_of(leaf)?;
    match Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::Actions, &proof)) {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofTableNotInBlock)) => {}
        other => return Err(format!("a proof in a table the block did not write: want ProofTableNotInBlock, got {other:?}")),
    }
    let wider = Tree::build(&Leaves::of(leaf, vec![[9_u8; 32]])).and_then(|tree| tree.proof(0)).map_err(shown)?;
    match Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &wider)) {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofSizeNotTheBlocks)) => {}
        other => return Err(format!("a proof over two leaves of a block of one: want ProofSizeNotTheBlocks, got {other:?}")),
    }
    let _good = Stood::on(&chain, [Commit::of(1, 100)], chosen.clone(), Claim::of(1, Table::UnitVersions, &proof)).map_err(shown)?;
    Ok(())
}

#[test]
fn connected_a_fact_offered_to_the_read_names_its_version_or_is_refused_jg316() -> Result<(), String> {
    let (wall, unit, other, marked) = (id::issue(), id::issue(), id::issue(), id::issue());
    let versions = [version(wall, unit, 1, 100, [1_u8; 32])?];
    let own = fact_on(&versions[0], 1, marked, time(100)?, Stance::Assert)?;
    let of_another_unit = FactRow::stored(wall, other, versions[0].tx(), 2, marked, time(100)?, Stance::Assert).map_err(shown)?;
    let of_no_version = FactRow::stored(wall, unit, id::issue(), 2, marked, time(100)?, Stance::Assert).map_err(shown)?;
    for (foreign, what) in [(of_another_unit, "a fact of another unit"), (of_no_version, "a fact of a transaction no version names")] {
        let refused = dates_in_force(marked, &versions, &[own.clone(), foreign]);
        if refused.as_ref().err() != Some(&Refusal::Record(record::refusal::Refusal::RowForeign)) {
            return Err(format!("{what}: want RowForeign, got {refused:?}"));
        }
    }
    let _good = dates_in_force(marked, &versions, &[own]).map_err(shown)?;
    Ok(())
}
