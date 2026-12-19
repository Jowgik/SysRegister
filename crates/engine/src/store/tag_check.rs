//! Checking a row's tag under its wall's key.

use super::tagged::Tagged;
use super::work::Work;
use crate::keys::KeyService;
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{self, Cell, Cells, RowColumn, Stored};
use store::tag::TagRefusal;

impl Work {
    /// The row's tag is the tag of the row `value` stands for, under the key of the row's wall: the one check of E4, the same
    /// leaf the writer made the tag over (`store::stored::Tagged::tag_leaf`, the leaf of the row's own insert). A row with no tag fails it.
    /// The wall and the tag are the two cells `Prepared::with_tag_of` selects after the row's own.
    pub(super) async fn held<S: Stored>(value: &S, cells: &[Cell], keys: &dyn KeyService) -> Result<Tagged, Refusal> {
        let after = stored::Row::of(vec![RowColumn::Wall, RowColumn::Tag], cells.get(S::columns().len()..).ok_or(UnitRefusal::StoredColumnMissing)?);
        let wall = after.id(&RowColumn::Wall)?;
        let Some(tag) = after.bytes_or_absent(&RowColumn::Tag)? else {
            return Ok(Tagged::Fails);
        };
        let leaf = stored::Tagged::tag_leaf(value)?;
        match keys.wall_key(wall).await?.holds(&leaf, tag) {
            Ok(()) => Ok(Tagged::Holds),
            Err(TagRefusal::Mismatch) => Ok(Tagged::Fails),
            Err(TagRefusal::KeyUnusable) => Err(TagRefusal::KeyUnusable.into()),
        }
    }
}
