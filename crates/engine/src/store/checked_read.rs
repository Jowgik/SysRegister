//! Reading rows back as their unit's type, each after its tag is checked.

use super::around::Around;
use super::selected::Selected;
use super::tagged::Tagged;
use super::work::Work;
use crate::keys::KeyService;
use crate::refusal::Refusal;
use sqlx::postgres::PgRow;
use store::stored::{self, Reads};

impl Work {
    /// Select rows of one unit's table inside this transaction, each read back as the unit's own type after its tag is checked
    /// under its wall's key (design.md E4): a row whose tag fails is never returned.
    ///
    /// # Errors
    /// The database library's refusal, or the unit's refusal of a row it cannot read; `RowTagFailed` when a row's tag is not
    /// its row's; `WallKeyUnavailable` when the service holds no key for a row's wall.
    pub(crate) async fn select<S: Reads>(&mut self, select: Selected) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let rows = self.transaction.rows(&select.with_tag_of::<S>()?).await?;
        match self.around {
            Around::Refuse => Self::read_all(rows, self.keys.as_ref()).await,
            Around::Skip => Self::read_around(rows, self.keys.as_ref()).await,
        }
    }

    /// Rows as the database returned them, each decoded into its cells, read by its unit (`store::stored::Cells`) and held to
    /// its tag under its wall's key.
    pub(crate) async fn read_all<S: Reads>(rows: Vec<PgRow>, keys: &dyn KeyService) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let mut read = Vec::with_capacity(rows.len());
        for row in rows {
            let cells = Self::cells_of(&row)?;
            let value = S::read(&stored::Row::of(S::columns(), &cells))?;
            match Self::held(&value, &cells, keys).await? {
                Tagged::Holds => read.push(value),
                Tagged::Fails => return Err(Refusal::RowTagFailed),
            }
        }
        Ok(read)
    }

    /// Rows of many walls as `read_all` reads them, each with what its own wall's key says of it: held, or the refusal that is that
    /// wall's alone (`RowTagFailed`, `WallKeyUnavailable`), so one wall's refusal is never another's. Any other refusal is the read's.
    pub(crate) async fn read_each<S: Reads>(rows: Vec<PgRow>, keys: &dyn KeyService) -> Result<Vec<(S, Result<(), Refusal>)>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let mut read = Vec::with_capacity(rows.len());
        for row in rows {
            let cells = Self::cells_of(&row)?;
            let value = S::read(&stored::Row::of(S::columns(), &cells))?;
            let held = match Self::held(&value, &cells, keys).await {
                Ok(Tagged::Holds) => Ok(()),
                Ok(Tagged::Fails) => Err(Refusal::RowTagFailed),
                Err(Refusal::WallKeyUnavailable) => Err(Refusal::WallKeyUnavailable),
                Err(refused) => return Err(refused),
            };
            read.push((value, held));
        }
        Ok(read)
    }

    /// Rows as `read_all` reads them, but a row whose tag fails is left out.
    async fn read_around<S: Reads>(rows: Vec<PgRow>, keys: &dyn KeyService) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let mut read = Vec::with_capacity(rows.len());
        for row in rows {
            let cells = Self::cells_of(&row)?;
            let value = S::read(&stored::Row::of(S::columns(), &cells))?;
            match Self::held(&value, &cells, keys).await? {
                Tagged::Holds => read.push(value),
                Tagged::Fails => {}
            }
        }
        Ok(read)
    }
}
