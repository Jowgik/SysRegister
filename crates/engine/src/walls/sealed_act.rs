//! The read of the act one signed head seals, for the notice a webhook carries (ADR 0014: "the transaction, the outcome, the units
//! touched and the head number").

use crate::cause::Cause;
use crate::read::Read;
use crate::refusal::Refusal;
use crate::sealing::{BlockColumn, BlockRow, Sealed};
use crate::store::Prepared;
use crate::walls::door::Walls;
use base::id::Uuid;
use base::mark::Read as Marked;
use record::state::VersionRow;
use seal::publish::Published;
use seal::refusal::Refusal as SealRefusal;
use std::collections::BTreeSet;
use store::record::state::VersionColumn;
use store::stored::{Cell, Reads};
use store::transaction::Column as TransactionColumn;

/// What came of an act a signed head seals, as its transaction's header records it, its cause left in the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CameTo {
    /// The act applied.
    Applied,
    /// The act was refused, and the refusal is recorded.
    Refused,
}

/// What the block of one signed head seals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SealedAct {
    /// An act: its transaction, what came of it and the units it made a version of.
    Act {
        /// The act's transaction.
        transaction: Uuid,
        /// What came of it.
        came: CameTo,
        /// The units the act made a version of, the units its outcome route answers; none for a refused act.
        units: BTreeSet<Uuid>,
    },
    /// A repeat of a refusal, which has no transaction of its own.
    Repeat,
}

impl Walls {
    /// What the block `sealed` signs holds, read with no writer: the block at the head's number in the head's wall, held to the head the
    /// sealer signed, then the transaction's header and the versions it made, each row checked under the wall's key (design.md E4).
    ///
    /// # Errors
    /// `BlockNotInChain` when the wall holds no block at the number; `HeadSignatureRefused` when the block's head is not the one signed;
    /// `CommitTransactionNotStored` when the block's transaction is not stored; the database library's refusal; `RowTagFailed`.
    pub async fn sealed_act(&self, sealed: &Published) -> Result<SealedAct, Refusal> {
        let wall = sealed.wall();
        let blocks: Vec<BlockRow<Marked>> = self.of_wall(wall, &Read::<BlockRow<Marked>>::of()?.equals(BlockColumn::Sequence, Cell::Int(sealed.sequence()))).await?;
        let block = blocks.into_iter().next().ok_or(Refusal::Seal(SealRefusal::BlockNotInChain))?;
        if block.head() != sealed.head() {
            return Err(Refusal::Seal(SealRefusal::HeadSignatureRefused));
        }
        let transaction = match block.sealed() {
            Sealed::Act(transaction) => transaction,
            Sealed::Repeat(_trigger) => return Ok(SealedAct::Repeat),
        };
        let headers: Vec<transaction::Header<Cause, Marked>> =
            self.of_wall(wall, &Read::<transaction::Header<Cause, Marked>>::of()?.equals(TransactionColumn::Id, Cell::Id(transaction))).await?;
        let header = headers.into_iter().next().ok_or(Refusal::Seal(SealRefusal::CommitTransactionNotStored))?;
        let came = match header.outcome() {
            transaction::outcome::Outcome::Applied => CameTo::Applied,
            transaction::outcome::Outcome::Refused(_cause) => CameTo::Refused,
        };
        let versions: Vec<VersionRow<Marked>> = self.of_wall(wall, &Read::<VersionRow<Marked>>::of()?.equals(VersionColumn::Tx, Cell::Id(transaction))).await?;
        Ok(SealedAct::Act { transaction, came, units: versions.iter().map(VersionRow::unit).collect() })
    }

    /// The rows of `read` in `wall`, by the one select of the engine's own reads.
    pub(super) async fn of_wall<S: Reads>(&self, wall: Uuid, read: &Read<S>) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        self.select_open::<S>(wall, Prepared::select(&read.rows())?.of_wall::<S>(wall)?).await
    }
}
