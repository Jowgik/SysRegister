//! Answers the state of a unit at a business date.

use super::claim::Claim;
use super::dated_answer::{Dated, Proven};
use super::dates_in_force::dates_in_force;
use super::head::head_at;
use super::in_force::in_force;
use super::state::State;
use super::stood::Stood;
use super::table::Read;
use super::written::Written;
use crate::grant::ReadScope;
use crate::refusal::Refusal;
use crate::sealing::Blocks;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use seal::refusal::Refusal as SealRefusal;
use seal::verify::Verdict;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::stored::Cell;
use unit::records::BusinessDate;

/// The business-date read, the engine's one read path for it (docs/design/business-date.md, "The read: one rule for every wall").
impl Walls {
    /// The state of `unit` in the wall `by` serves as it stood at the business date `date`, for the reader whose read grant is
    /// `scope`: the grant is held first, then the kind's marked date (`marker`), the wall's head at the date (`head_at`), the version
    /// in force (`in_force`), the proof of its leaf in the block that sealed it, held under that head in the wall's chain found intact
    /// against the sealer's latest head (`Stood::on`), both blocks checked against the sealer's anchored heads, and the state its
    /// chain's prefix rebuilds (`State::rebuilt`). Every row is read through the wall's predicate, and nothing is written.
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the read grant does not reach the unit; `UnitUnknown` when the wall holds no such unit;
    /// `UnitOfNoKindInForce` when no act of the wall carried the kind version the unit names, and the refusal of its mod;
    /// `NoBusinessDateMarked` when that kind marks no date; `NoHeadAtDate` when no block was committed at or before the date, or the
    /// head store holds no head at the version's block or the head; `BusinessDateNotTime`, `RowForeign` and `VersionOfAnotherUnit` of
    /// `dates_in_force`; the seal's `TransactionNotSealed`, `BlockNotInChain`, `SealedAfterHead`, `ProofIndexOutOfRange` and its
    /// refusals of the proof; `ChainNotIntact`; `PublishUnreachable`, `OfAnotherWall`, `HeadOfAnotherNumber` and
    /// `HeadSignatureRefused` of the anchored heads; `AmountOverflow`; the abstract unit's `TimeBeforeEpoch` for a date before 1970;
    /// the database's refusal and the refusal of a row whose tag fails.
    pub async fn as_of_date(&self, by: &Writer, scope: &ReadScope, unit: Uuid, date: i64) -> Result<Dated, Refusal> {
        if !scope.reaches(unit) {
            return Err(Refusal::Node(node::refusal::Refusal::NotGranted));
        }
        let started: Vec<record::start::Start<base::mark::Read>> =
            self.select(by, &Read::<record::start::Start<base::mark::Read>>::of()?.equals(StartColumn::Unit, Cell::Id(unit))).await?;
        let start = started.first().ok_or(Refusal::Record(RecordRefusal::UnitUnknown))?;
        let marked = match self.marker_of(by, start.under()).await? {
            BusinessDate::Marked(attribute) => attribute,
            BusinessDate::Unmarked => return Err(Refusal::NoBusinessDateMarked),
        };
        let versions: Vec<record::state::VersionRow<base::mark::Read>> =
            self.select(by, &Read::<record::state::VersionRow<base::mark::Read>>::of()?.equals(VersionColumn::Unit, Cell::Id(unit)).as_of(date)?).await?;
        let Written { facts, holdings } = self.rows_of(by, unit, &versions).await?;
        let publication = self.anchor().heads().latest(by.wall()).await?.publication(self.anchor().key())?;
        let mut work = self.begin(by).await?;
        let read = Blocks::read(&mut work).await;
        let blocks = work.ended(read).await?;
        let committed = self.committed(by, &blocks, date).await?;
        let _head = head_at(committed.iter().cloned(), date).ok_or(Refusal::NoHeadAtDate)?;
        let dated = dates_in_force(marked, &versions, &facts)?;
        let Some(chosen) = in_force(&dated, date) else { return Ok(Dated::Absent) };
        let sealing = blocks.sealing(chosen.version().tx()).ok_or(SealRefusal::TransactionNotSealed)?;
        let intact = match blocks.into_chain().intact(&publication)? {
            Verdict::Intact(intact) => intact,
            Verdict::Tampered(report) => return Err(Refusal::ChainNotIntact(Box::new(report))),
        };
        let proof = self.proof_of(by, chosen.version()).await?;
        let stood = Stood::on(&intact, committed.iter().cloned(), chosen.clone(), Claim::of(sealing, seal::table::Table::UnitVersions, &proof))?;
        let sealing_head = self.anchored(by, stood.sealing()).await?;
        let head_signed = self.anchored(by, stood.head()).await?;
        let state = State::rebuilt(&chosen, &versions, &facts, &holdings)?.within(scope, unit);
        Ok(Dated::Stood(Box::new(Proven {
            version: stood.version().clone(),
            date: chosen.date(),
            state,
            sealing: stood.sealing().clone(),
            sealing_head,
            proof,
            head: stood.head().clone(),
            head_signed,
        })))
    }
}
