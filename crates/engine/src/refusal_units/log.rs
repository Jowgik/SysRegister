//! The log of the units a wall's refused moves name, read from the store: its blocks, the rows they seal and the tip a writer goes on from.

use crate::refusal::Refusal;
use crate::refusal_units::names::RefusalUnitColumn;
use crate::refusal_units::row::RefusalUnitRow;
use crate::refusal_units::seal_names::RefusalSealColumn;
use crate::refusal_units::seal_row::RefusalSealRow;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use sea_query::{Order, Query};
use seal::head::HeadSource;
use seal::refusal_log::log_of;
use seal::table::Table as SealTable;
use seal::tip::Tip;
use seal::verify::{Chain, Verdict};
use std::collections::BTreeMap;
use store::stored::{Cells, Stored};
use store::wall;

/// The table name the log's blocks count their one entry under: the commands', the table of the command each refusal answers. A name of
/// its own in the seal's list adds a count and a root to the wall's blocks table, whose statement is released; the log's id keeps its
/// heads apart from the wall's whatever the entry is called.
pub(crate) const LOGGED: SealTable = SealTable::Commands;

/// The blocks of a wall's log as the store holds them, unchecked.
#[derive(Debug)]
pub struct RefusalLog {
    pub(super) chain: Chain,
    /// The refusal each block seals the units of, by the block's number.
    pub(super) sealed: BTreeMap<i64, Uuid>,
    /// The blocks their unit could not read, each by its number with the refusal.
    pub(super) unreadable: Vec<(i64, Refusal)>,
}

impl RefusalLog {
    /// The blocks as the seal's chain.
    pub(crate) fn into_chain(self) -> Chain {
        self.chain
    }
}

/// The unit rows of a wall as the store holds them, by the refusal each belongs to.
#[derive(Debug)]
pub struct UnitRows {
    /// The rows their unit read, each refusal's in the order of their lines.
    pub(super) read: BTreeMap<Uuid, Vec<RefusalUnitRow<Read>>>,
    /// The refusals of the rows it could not read, each with the refused move the row is kept under.
    pub(super) refused: Vec<(Uuid, Refusal)>,
}

impl Work {
    /// The log of this transaction's wall. No tag is checked, as for the wall's blocks (`Blocks::read`): the verification names a changed
    /// row and uses none of them.
    ///
    /// # Errors
    /// The database's refusal, the seal's refusal of a stored block, or the store's refusal of a number that cannot be read.
    pub(crate) async fn refusal_log(&mut self) -> Result<RefusalLog, Refusal> {
        let of = self.wall();
        let log = log_of(of)?;
        let select = Prepared::select(
            &Query::select()
                .columns(RefusalSealRow::<Read>::columns())
                .from(RefusalSealColumn::Table)
                .and_where(wall::holds(of, RefusalSealColumn::Wall))
                .order_by(RefusalSealColumn::Number, Order::Asc)
                .to_owned(),
        )?;
        let rows = self.select_carrying::<RefusalSealRow<Read>>(select, RefusalSealColumn::Number).await?;
        let sealed = rows.read.iter().map(|row| (row.number(), row.tx())).collect();
        let blocks = rows.read.iter().map(|row| row.block(log)).collect::<Result<Vec<_>, _>>()?;
        let mut unreadable = Vec::new();
        for row in rows.unread {
            let number = row.carried(RefusalSealColumn::Number)?.int(&RefusalSealColumn::Number)?;
            unreadable.push((number, row.into_refusal()));
        }
        Ok(RefusalLog { chain: Chain::of(log, blocks), sealed, unreadable })
    }

    /// The unit rows of this transaction's wall, no tag checked.
    ///
    /// # Errors
    /// The database's refusal, or the store's refusal of a transaction that cannot be read.
    pub(crate) async fn refusal_units(&mut self) -> Result<UnitRows, Refusal> {
        let select = Prepared::of_wall::<RefusalUnitRow<Read>>(RefusalUnitColumn::Wall, self.wall())?;
        let rows = self.select_carrying::<RefusalUnitRow<Read>>(select, RefusalUnitColumn::Tx).await?;
        let mut refused = Vec::new();
        for row in rows.unread {
            let tx = row.carried(RefusalUnitColumn::Tx)?.id(&RefusalUnitColumn::Tx)?;
            refused.push((tx, row.into_refusal()));
        }
        Ok(UnitRows { read: RefusalUnitRow::by_refusal(rows.read), refused })
    }

    /// The tip a writer goes on from in the wall's log, as `resume` gives the wall's own: after the last block of a log that holds together
    /// against the latest head the sealer signed of it, or the tip of a log with none.
    ///
    /// # Errors
    /// As `resume`, for the log; the refusal of a block its unit cannot read.
    pub(crate) async fn resume_refusals(&mut self, heads: &(impl HeadSource + ?Sized), key: &ed25519_dalek::VerifyingKey) -> Result<Tip, Refusal> {
        let publication = heads.latest(log_of(self.wall())?).await?.publication(key)?;
        let RefusalLog { chain, sealed: _, unreadable } = self.refusal_log().await?;
        if let Some((_number, refused)) = unreadable.into_iter().next() {
            return Err(refused);
        }
        match chain.intact(&publication)? {
            Verdict::Intact(intact) => Ok(Tip::after(&intact)),
            Verdict::Tampered(report) => Err(Refusal::ChainNotIntact(Box::new(report))),
        }
    }
}
