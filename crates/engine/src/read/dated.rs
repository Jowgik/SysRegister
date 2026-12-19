//! Proves the marked facts that stood at a date.

use super::claim::Claim;
use super::commit::Commit;
use super::dated_fact::DatedFact;
use super::dated_source::DatedSource;
use super::head::head_at;
use crate::refusal::Refusal;

impl<'a> DatedFact<'a> {
    /// The fact, proven included in the head numbered `head` of `chain` by `claim`, when its version stood at `bound`: the
    /// version's act is at or before `bound` and the version's leaf is in the table of the block the claim names, which is at or
    /// below the head. `None` when the version's act is after `bound`, so a fact written after the date is not read.
    ///
    /// # Errors
    /// `RowForeign` when the version is not the fact's (wall, unit or transaction differs); the seal's `BlockNotInChain` and
    /// `SealedAfterHead` for a block the chain does not hold or one above the head; the seal's refusal of the proof when the
    /// sealing block did not write the version (`ProofTableNotInBlock`, `ProofSizeNotTheBlocks`, `ProofPathLength`,
    /// `ProofDoesNotReachRoot`).
    fn proven(
        chain: &'a seal::verify::Intact,
        head: i64,
        version: &'a record::state::VersionRow<base::mark::Read>,
        fact: &'a record::fact::FactRow<base::mark::Read>,
        bound: i64,
        claim: Claim<'_>,
    ) -> Result<Option<Self>, Refusal> {
        if version.wall() != fact.wall() || version.unit() != fact.unit() || version.tx() != fact.tx() {
            return Err(Refusal::Record(record::refusal::Refusal::RowForeign));
        }
        if version.time() > bound {
            return Ok(None);
        }
        let included = claim.proven(chain, head, version.leaf())?;
        Ok(Some(Self { included, version, fact }))
    }
}

/// The asserted facts of the kind's marked business date whose value is a time at or before `bound`, each carried by a version
/// whose act is at or before `bound` and proven included in the head at that date, decoded in Rust (design/as-of.md 29: the
/// value's bytes carry its type and are not compared in SQL). A fact of the marked attribute that is no time is refused, and a
/// date with no head is refused rather than answered from the tip.
///
/// # Errors
/// `NoBusinessDateMarked` when the kind marks none; `NoHeadAtDate` when no block was committed at or before `bound`;
/// `BusinessDateNotTime` when the marked attribute holds a value no time; the refusals of `DatedFact::proven` for an offered
/// fact its version does not carry or the head does not include.
pub fn dated<'a>(
    chain: &'a seal::verify::Intact,
    committed: impl IntoIterator<Item = Commit>,
    sources: impl IntoIterator<Item = DatedSource<'a>>,
    date: unit::records::BusinessDate,
    bound: i64,
) -> Result<Vec<DatedFact<'a>>, Refusal> {
    let unit::records::BusinessDate::Marked(attribute) = date else { return Err(Refusal::NoBusinessDateMarked) };
    let head = head_at(committed, bound).ok_or(Refusal::NoHeadAtDate)?;
    let mut held = Vec::new();
    for source in sources {
        let (fact, version, claim) = (source.fact, source.version, source.claim);
        if fact.attribute() != attribute {
            continue;
        }
        if fact.stance() == record::fact::Stance::Retract {
            continue;
        }
        let at = fact.value().time_or(Refusal::BusinessDateNotTime)?;
        if at > bound {
            continue;
        }
        if let Some(dated) = DatedFact::proven(chain, head, version, fact, bound, claim)? {
            held.push(dated);
        }
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use super::{dated, Claim, Commit, DatedFact, DatedSource};
    use crate::read::fixture::{chain_with, version_leaf};
    use crate::refusal::Refusal;
    use base::fact::FactValue;
    use base::id::{self, Uuid};
    use base::mark::Read as ReadMark;
    use record::fact::{FactRow, Stance};
    use record::state::VersionRow;
    use seal::table::Table;
    use unit::records::BusinessDate;

    /// A fact as the version carries it: of the version's wall, unit and transaction, at line 1.
    fn fact_on(version: &VersionRow<ReadMark>, attribute: Uuid, value: FactValue, stance: Stance) -> Result<FactRow<ReadMark>, String> {
        FactRow::stored(version.wall(), version.unit(), version.tx(), 1, attribute, value, stance).map_err(|refusal| format!("a fact refused: {refusal:?}"))
    }

    #[test]
    fn correct_a_marked_business_date_reads_its_asserted_facts_at_or_before_it() -> Result<(), String> {
        let (unit, marker, other) = (id::issue(), id::issue(), id::issue());
        let leaf = [9_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let claim = Claim::of(1, Table::UnitVersions, &proof);
        let time = |at: i64| FactValue::time(at).map_err(|refusal| format!("a time refused: {refusal:?}"));
        let early_version = version_leaf(unit, 1, 100, leaf)?;
        let at_version = version_leaf(unit, 2, 100, leaf)?;
        let late_version = version_leaf(unit, 3, 100, leaf)?;
        let back_version = version_leaf(unit, 4, 100, leaf)?;
        let other_version = version_leaf(unit, 5, 100, leaf)?;
        let early = fact_on(&early_version, marker, time(100)?, Stance::Assert)?;
        let at = fact_on(&at_version, marker, time(200)?, Stance::Assert)?;
        let late = fact_on(&late_version, marker, time(300)?, Stance::Assert)?;
        let taken_back = fact_on(&back_version, marker, time(50)?, Stance::Retract)?;
        let unrelated = fact_on(&other_version, other, time(50)?, Stance::Assert)?;
        let entries = [DatedSource::of(&early, &early_version, claim.clone()), DatedSource::of(&at, &at_version, claim.clone()), DatedSource::of(&late, &late_version, claim.clone()), DatedSource::of(&taken_back, &back_version, claim.clone()), DatedSource::of(&unrelated, &other_version, claim)];
        let held = dated(&chain, [Commit::of(1, 200)], entries, BusinessDate::Marked(marker), 200)
            .map_err(|refusal| format!("a dated read refused: {refusal:?}"))?;
        let read: Vec<&FactRow<ReadMark>> = held.iter().map(DatedFact::fact).collect();
        let want = vec![&early, &at];
        if read != want {
            return Err(format!("the marked date at or before 200: want the early and at-date facts only, got {} facts", read.len()));
        }
        Ok(())
    }

    #[test]
    fn correct_a_kind_with_no_business_date_and_a_non_time_fact_are_refused() -> Result<(), String> {
        let (unit, marker) = (id::issue(), id::issue());
        let leaf = [5_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let version = version_leaf(unit, 1, 10, leaf)?;
        let not_a_time = fact_on(&version, marker, FactValue::text("not a time").map_err(|refusal| format!("a text refused: {refusal:?}"))?, Stance::Assert)?;
        let unmarked = dated(&chain, [Commit::of(1, 10)], [DatedSource::of(&not_a_time, &version, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Unmarked, 10);
        if unmarked != Err(Refusal::NoBusinessDateMarked) {
            return Err(format!("a kind with no business date want NoBusinessDateMarked, got {unmarked:?}"));
        }
        let refused = dated(&chain, [Commit::of(1, 10)], [DatedSource::of(&not_a_time, &version, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 10);
        if refused != Err(Refusal::BusinessDateNotTime) {
            return Err(format!("a non-time fact marked as a date want BusinessDateNotTime, got {refused:?}"));
        }
        Ok(())
    }

    #[test]
    fn correct_a_fact_written_after_the_date_is_invisible_and_one_at_the_date_is_read() -> Result<(), String> {
        let (unit, marker) = (id::issue(), id::issue());
        let leaf = [2_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let claim = Claim::of(1, Table::UnitVersions, &proof);
        let time = |at: i64| FactValue::time(at).map_err(|refusal| format!("a time refused: {refusal:?}"));
        let at_version = version_leaf(unit, 1, 200, leaf)?;
        let after_version = version_leaf(unit, 2, 300, leaf)?;
        let at = fact_on(&at_version, marker, time(200)?, Stance::Assert)?;
        let after = fact_on(&after_version, marker, time(200)?, Stance::Assert)?;
        let held = dated(&chain, [Commit::of(1, 200)], [DatedSource::of(&at, &at_version, claim.clone()), DatedSource::of(&after, &after_version, claim)], BusinessDate::Marked(marker), 200)
            .map_err(|refusal| format!("a dated read refused: {refusal:?}"))?;
        let read: Vec<&FactRow<ReadMark>> = held.iter().map(DatedFact::fact).collect();
        let want = vec![&at];
        if read != want {
            return Err(format!("as of 200 want the fact at the date and the fact written after it invisible, got {} facts", read.len()));
        }
        Ok(())
    }

    #[test]
    fn correct_a_date_with_no_head_refuses_the_facts_read() -> Result<(), String> {
        let (unit, marker) = (id::issue(), id::issue());
        let leaf = [4_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let version = version_leaf(unit, 1, 200, leaf)?;
        let fact = fact_on(&version, marker, FactValue::time(200).map_err(|refusal| format!("a time refused: {refusal:?}"))?, Stance::Assert)?;
        let none: [Commit; 0] = [];
        let refused = dated(&chain, none, [DatedSource::of(&fact, &version, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 200);
        if refused != Err(Refusal::NoHeadAtDate) {
            return Err(format!("a date with no head want NoHeadAtDate, got {refused:?}"));
        }
        Ok(())
    }

    #[test]
    fn correct_the_head_proof_refuses_a_fact_the_head_does_not_include() -> Result<(), String> {
        let (unit, marker) = (id::issue(), id::issue());
        let (chain, proof) = chain_with([7_u8; 32])?;
        let version = version_leaf(unit, 1, 200, [8_u8; 32])?;
        let fact = fact_on(&version, marker, FactValue::time(200).map_err(|refusal| format!("a time refused: {refusal:?}"))?, Stance::Assert)?;
        let refused = dated(&chain, [Commit::of(1, 200)], [DatedSource::of(&fact, &version, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 200);
        match refused {
            Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
            other => Err(format!("an offered fact the head does not include want ProofDoesNotReachRoot, got {other:?}")),
        }
    }

    #[test]
    fn correct_a_fact_not_of_its_version_is_refused() -> Result<(), String> {
        let (unit, other, marker) = (id::issue(), id::issue(), id::issue());
        let leaf = [6_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let version = version_leaf(unit, 1, 200, leaf)?;
        let foreign = FactRow::stored(version.wall(), other, version.tx(), 1, marker, FactValue::time(200).map_err(|refusal| format!("a time refused: {refusal:?}"))?, Stance::Assert)
            .map_err(|refusal| format!("a fact refused: {refusal:?}"))?;
        let refused = dated(&chain, [Commit::of(1, 200)], [DatedSource::of(&foreign, &version, Claim::of(1, Table::UnitVersions, &proof))], BusinessDate::Marked(marker), 200);
        match refused {
            Err(Refusal::Record(record::refusal::Refusal::RowForeign)) => Ok(()),
            other => Err(format!("a fact of another unit want RowForeign, got {other:?}")),
        }
    }
}
