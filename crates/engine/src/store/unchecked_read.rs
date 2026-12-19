//! Reading rows without checking their tags, for the seal's verification.

use super::selected::Selected;
use super::unread::Unread;
use super::work::Work;
use crate::refusal::Refusal;
use sea_query::IntoIden;
use store::stored::{self, Reads};

impl Work {
    /// Select rows without checking their tags (only the seal's verification reads this way; the sealer holds no wall key), and a row its unit cannot read does not end the read: it is handed back as it was
    /// stored, with the refusal, so the seal's verification names it and goes on (design.md E5: a finding, never an error).
    ///
    /// # Errors
    /// The database library's refusal, or a column of a row that is no cell the engine stores.
    pub(crate) async fn select_readable<S: Reads>(&mut self, select: Selected) -> Result<(Vec<S>, Vec<Unread>), Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        self.readable::<S>(select.columns_of::<S>(Vec::new())?).await
    }

    /// Select rows as `select_readable` does, each also carrying the cell of `carried` after its own, so a row its unit cannot
    /// read still names that cell by its place (`Unread::carried`): the key a seal's finding names, the number of a block.
    ///
    /// # Errors
    /// As `select_readable`.
    pub(crate) async fn select_carrying<S: Reads>(&mut self, select: Selected, carried: S::Column) -> Result<(Vec<S>, Vec<Unread>), Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        self.readable::<S>(select.columns_of::<S>(vec![carried.into_iden()])?).await
    }

    async fn readable<S: Reads>(&mut self, select: Selected) -> Result<(Vec<S>, Vec<Unread>), Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let rows = self.transaction.rows(&select).await?;
        let own = S::columns().len();
        let mut read = Vec::with_capacity(rows.len());
        let mut unread = Vec::new();
        for row in rows {
            let cells = Self::cells_of(&row)?;
            match S::read(&stored::Row::of(S::columns(), &cells)) {
                Ok(value) => read.push(value),
                Err(refusal) => unread.push(Unread { cells, own, refusal: Refusal::from(refusal) }),
            }
        }
        Ok((read, unread))
    }
}
