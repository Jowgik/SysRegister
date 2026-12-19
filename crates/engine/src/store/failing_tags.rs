//! The rows whose tags fail, for the audit of a wall.

use super::selected::Selected;
use super::tagged::Tagged;
use super::work::Work;
use crate::refusal::Refusal;
use store::stored::{self, Reads};

impl Work {
    /// The rows of `S` the select reads whose tag fails: each is read, its tag checked under its wall's key, and handed back when
    /// the tag is not the row's. Only the audit of a wall reads this way (`sealing::held`).
    ///
    /// # Errors
    /// The database library's refusal, or the unit's refusal of a row it cannot read; `WallKeyUnavailable`.
    pub(crate) async fn failing_tags<S: Reads>(&mut self, select: Selected) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let rows = self.transaction.rows(&select.with_tag_of::<S>()?).await?;
        let mut failing = Vec::new();
        for row in rows {
            let cells = Self::cells_of(&row)?;
            let value = S::read(&stored::Row::of(S::columns(), &cells))?;
            match Self::held(&value, &cells, self.keys.as_ref()).await? {
                Tagged::Holds => {}
                Tagged::Fails => failing.push(value),
            }
        }
        Ok(failing)
    }
}
