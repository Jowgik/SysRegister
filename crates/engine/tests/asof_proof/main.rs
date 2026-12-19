//! A version sealed in an earlier block than the head at the date is proven against the block that sealed it, held at or below the
//! head in the wall's intact chain (docs/design/as-of.md, point 4; founder-rulings.md, 2026-11-29, "A confirmed" and "D1"). At
//! f66d38bf `Stood::at` and `DatedFact::proven` ran `Block::proves` on the head alone, which holds only the leaves its own commit
//! wrote, so a unit last changed before the head's commit could not be read as of any later date. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), String>`.

use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as ReadMark;
use engine::read::{dated, Claim, Commit, DatedFact, DatedSource, Stood};
use engine::refusal::Refusal;
use record::fact::{FactRow, Stance};
use record::state::VersionRow;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::table::Table;
use seal::tip::Tip;
use seal::tree::{Proof, Tree};
use seal::verify::{Chain, Intact, Verdict};
use seal::written::Written;
use unit::records::BusinessDate;

/// The leaf block 1 sealed (unit A's version) and the leaf block 2 sealed (unit B's version).
const FIRST: [u8; 32] = [1_u8; 32];
const SECOND: [u8; 32] = [2_u8; 32];

/// A wall's two blocks as the verifier finds them intact: block 1 sealed `FIRST`, block 2 sealed `SECOND`, each alone in its
/// versions table.
fn chain() -> Result<(Uuid, Intact), String> {
    let wall = id::issue();
    let mut tip = Tip::new(wall);
    let mut stored = Vec::new();
    for leaf in [FIRST, SECOND] {
        let (block, next) = tip.seal(&Written::of(Table::UnitVersions, Leaves::of(leaf, Vec::new())), [0_u8; 32]).map_err(|refusal| format!("a block refused: {refusal:?}"))?;
        stored.push(block.stored());
        tip = next;
    }
    match Chain::of(wall, stored).intact(&Publication::Nothing).map_err(|refusal| format!("the chain refused: {refusal:?}"))? {
        Verdict::Intact(intact) => Ok((wall, intact)),
        Verdict::Tampered(report) => Err(format!("an untouched chain found tampered: {report:?}")),
    }
}

/// The proof of a leaf alone in its block's versions table.
fn proof_of(leaf: [u8; 32]) -> Result<Proof, String> {
    Tree::build(&Leaves::of(leaf, Vec::new())).and_then(|tree| tree.proof(0)).map_err(|refusal| format!("a proof refused: {refusal:?}"))
}

fn version(wall: Uuid, unit: Uuid, number: i64, at: i64, leaf: [u8; 32]) -> Result<VersionRow<ReadMark>, String> {
    VersionRow::stored(wall, unit, number, id::issue(), at, leaf).map_err(|refusal| format!("a version refused: {refusal:?}"))
}

/// Block 1 committed at 100 and block 2 at 200.
fn committed() -> [Commit; 2] {
    [Commit::of(1, 100), Commit::of(2, 200)]
}

#[test]
fn correct_a_version_sealed_in_an_earlier_block_is_proven_under_the_head_at_a_later_date() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let proof = proof_of(FIRST)?;
    let rows = [version(wall, id::issue(), 1, 100, FIRST)?];
    let stood = Stood::at(&chain, committed(), &rows, 300, Claim::of(1, Table::UnitVersions, &proof)).map_err(|refusal| format!("a version sealed in block 1 was refused at head 2: {refusal:?}"))?;
    let Some(stood) = stood else { return Err(String::from("the version written at 100 was not read as of 300")) };
    if stood.version().version() != 1 || stood.sealing().sequence() != 1 || stood.head().sequence() != 2 {
        return Err(format!("want version 1 sealed in block 1 under head 2, got version {} sealed in {} under {}", stood.version().version(), stood.sealing().sequence(), stood.head().sequence()));
    }
    Ok(())
}

#[test]
fn correct_a_claim_naming_the_wrong_block_is_refused_never_believed() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let proof = proof_of(FIRST)?;
    let rows = [version(wall, id::issue(), 1, 100, FIRST)?];
    let refused = Stood::at(&chain, committed(), &rows, 300, Claim::of(2, Table::UnitVersions, &proof));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
        other => Err(format!("a leaf block 1 sealed, claimed sealed by block 2: want ProofDoesNotReachRoot, got {other:?}")),
    }
}

#[test]
fn correct_a_claim_naming_a_block_above_the_head_at_the_date_is_refused() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let proof = proof_of(SECOND)?;
    let rows = [version(wall, id::issue(), 1, 100, SECOND)?];
    let refused = Stood::at(&chain, committed(), &rows, 150, Claim::of(2, Table::UnitVersions, &proof));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::SealedAfterHead)) => Ok(()),
        other => Err(format!("block 2 claimed under head 1: want SealedAfterHead, got {other:?}")),
    }
}

#[test]
fn correct_a_claim_naming_a_block_the_chain_does_not_hold_is_refused() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let proof = proof_of(FIRST)?;
    let rows = [version(wall, id::issue(), 1, 100, FIRST)?];
    let refused = Stood::at(&chain, committed(), &rows, 300, Claim::of(7, Table::UnitVersions, &proof));
    match refused {
        Err(Refusal::Seal(seal::refusal::Refusal::BlockNotInChain)) => Ok(()),
        other => Err(format!("block 7 of a chain of two: want BlockNotInChain, got {other:?}")),
    }
}

#[test]
fn correct_a_date_before_every_commit_has_no_head_and_is_refused() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let proof = proof_of(FIRST)?;
    let rows = [version(wall, id::issue(), 1, 100, FIRST)?];
    let refused = Stood::at(&chain, committed(), &rows, 50, Claim::of(1, Table::UnitVersions, &proof));
    if refused != Err(Refusal::NoHeadAtDate) {
        return Err(format!("a date before block 1: want NoHeadAtDate, got {refused:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_fact_whose_version_was_sealed_in_an_earlier_block_is_read_under_the_head_at_the_date() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let (marker, unit) = (id::issue(), id::issue());
    let proof = proof_of(FIRST)?;
    let carrying = version(wall, unit, 1, 100, FIRST)?;
    let fact = FactRow::stored(carrying.wall(), carrying.unit(), carrying.tx(), 1, marker, FactValue::time(150).map_err(|refusal| format!("a time refused: {refusal:?}"))?, Stance::Assert)
        .map_err(|refusal| format!("a fact refused: {refusal:?}"))?;
    let held = dated(&chain, committed(), [DatedSource::of(&fact, &carrying, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 300)
        .map_err(|refusal| format!("a fact sealed in block 1 was refused at head 2: {refusal:?}"))?;
    let read: Vec<(&FactRow<ReadMark>, i64, i64)> = held.iter().map(|found| (found.fact(), found.sealing().sequence(), found.head().sequence())).collect();
    if read != vec![(&fact, 1, 2)] {
        return Err(format!("want the one fact sealed in block 1 under head 2, got {} facts", read.len()));
    }
    Ok(())
}

#[test]
fn correct_a_fact_claimed_sealed_by_a_block_that_did_not_write_its_version_is_refused() -> Result<(), String> {
    let (wall, chain) = chain()?;
    let (marker, unit) = (id::issue(), id::issue());
    let proof = proof_of(FIRST)?;
    let carrying = version(wall, unit, 1, 100, FIRST)?;
    let fact = FactRow::stored(carrying.wall(), carrying.unit(), carrying.tx(), 1, marker, FactValue::time(150).map_err(|refusal| format!("a time refused: {refusal:?}"))?, Stance::Assert)
        .map_err(|refusal| format!("a fact refused: {refusal:?}"))?;
    let refused = dated(&chain, committed(), [DatedSource::of(&fact, &carrying, Claim::of(2, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 300);
    match refused.map(|held| held.iter().map(DatedFact::fact).count()) {
        Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
        other => Err(format!("a fact claimed sealed by block 2: want ProofDoesNotReachRoot, got {other:?}")),
    }
}
