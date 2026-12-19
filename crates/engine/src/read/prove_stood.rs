//! Proves the version that stood at a date.

use super::chosen::Chosen;
use super::claim::Claim;
use super::commit::Commit;
use super::head::head_at;
use super::last_stood::last_stood;
use super::stood::Stood;
use crate::refusal::Refusal;

impl<'a> Stood<'a> {
    /// The head at `date` and the version of the unit that stood at it, proven included in the head: the block `claim` names
    /// sealed the version's leaf (its proof reaches that block's root) and that block is at or below the head in `chain`.
    ///
    /// # Errors
    /// `NoHeadAtDate` when no block was committed at or before `date`, never answered from the tip; the seal's
    /// `BlockNotInChain` when the head or the sealing block is no block of the chain and `SealedAfterHead` when the sealing
    /// block is above the head; the seal's refusal of the proof when the sealing block did not write the version
    /// (`ProofTableNotInBlock`, `ProofSizeNotTheBlocks`, `ProofPathLength`, `ProofDoesNotReachRoot`).
    pub fn at(
        chain: &'a seal::verify::Intact,
        committed: impl IntoIterator<Item = Commit>,
        versions: &'a [record::state::VersionRow<base::mark::Read>],
        date: i64,
        claim: Claim<'_>,
    ) -> Result<Option<Self>, Refusal> {
        let head = head_at(committed, date).ok_or(Refusal::NoHeadAtDate)?;
        match last_stood(versions, date) {
            Some(version) => {
                let included = claim.proven(chain, head, version.leaf())?;
                Ok(Some(Self { included, version }))
            }
            None => Ok(None),
        }
    }

    /// The head at the business date `chosen` was chosen at and the version `in_force` chose there, proven included in that head:
    /// the block `claim` names sealed the version's leaf (its proof reaches that block's root) and that block is at or below the head
    /// in `chain`. The proof target is the version's own block, never the head and never the tip (docs/design/business-date.md, "Why
    /// the version's own block").
    ///
    /// # Errors
    /// As `at`: `NoHeadAtDate` when no block was committed at or before the date; the seal's `BlockNotInChain`, `SealedAfterHead`
    /// and its refusals of the proof.
    pub fn on(chain: &'a seal::verify::Intact, committed: impl IntoIterator<Item = Commit>, chosen: Chosen<'a>, claim: Claim<'_>) -> Result<Self, Refusal> {
        let head = head_at(committed, chosen.at).ok_or(Refusal::NoHeadAtDate)?;
        let included = claim.proven(chain, head, chosen.version.leaf())?;
        Ok(Self { included, version: chosen.version })
    }
}

#[cfg(test)]
mod tests {
    use super::{head_at, Claim, Commit, Stood};
    use crate::read::fixture::{chain_with, version_leaf};
    use crate::refusal::Refusal;
    use base::id;
    use seal::table::Table;

    #[test]
    fn correct_a_date_with_no_head_is_refused() -> Result<(), String> {
        let unit = id::issue();
        let leaf = [4_u8; 32];
        let (chain, proof) = chain_with(leaf)?;
        let rows = [version_leaf(unit, 1, 100, leaf)?];
        let none: [Commit; 0] = [];
        let refused = Stood::at(&chain, none.clone(), &rows, 50, Claim::of(1, Table::UnitVersions, &proof));
        if refused != Err(Refusal::NoHeadAtDate) {
            return Err(format!("a date with no head want NoHeadAtDate, got {refused:?}"));
        }
        if head_at(none, 50).is_some() {
            return Err(String::from("a head was found where no block was committed"));
        }
        Ok(())
    }

    #[test]
    fn correct_a_row_written_after_the_date_is_invisible_and_one_at_the_date_is_read() -> Result<(), String> {
        let unit = id::issue();
        let leaf_two = [2_u8; 32];
        let (chain, proof) = chain_with(leaf_two)?;
        let rows = [version_leaf(unit, 1, 100, [1_u8; 32])?, version_leaf(unit, 2, 200, leaf_two)?, version_leaf(unit, 3, 300, [3_u8; 32])?];
        let stood = Stood::at(&chain, [Commit::of(1, 200)], &rows, 200, Claim::of(1, Table::UnitVersions, &proof)).map_err(|refusal| format!("a stood refused: {refusal:?}"))?;
        let read = stood.as_ref().map(|held| held.version().version());
        if read != Some(2) {
            return Err(format!("as of 200 want version 2, and version 3 written after it invisible, got {read:?}"));
        }
        Ok(())
    }

    #[test]
    fn correct_the_head_proof_refuses_a_row_the_head_does_not_include() -> Result<(), String> {
        let unit = id::issue();
        let (chain, proof) = chain_with([7_u8; 32])?;
        let rows = [version_leaf(unit, 1, 200, [8_u8; 32])?];
        let refused = Stood::at(&chain, [Commit::of(1, 200)], &rows, 200, Claim::of(1, Table::UnitVersions, &proof));
        match refused {
            Err(Refusal::Seal(seal::refusal::Refusal::ProofDoesNotReachRoot)) => Ok(()),
            other => Err(format!("an offered row the head does not include want ProofDoesNotReachRoot, got {other:?}")),
        }
    }
}
