//! Tagging the rows of an insert under their wall's key.

use super::prepared::Prepared;
use crate::bind::Param;
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use store::tag::WallKey;

impl Prepared {
    /// The values of the statement with the row's tag in its slot, made under the wall's key: what an insert sends.
    pub(super) fn tagged(&self, key: &WallKey) -> Result<Vec<Param>, Refusal> {
        let mut params = self.params.clone();
        for (at, leaf) in &self.slots {
            let tag = key.tag(leaf)?;
            *params.get_mut(*at).ok_or(UnitRefusal::StatementMismatch)? = Param::Bytes(tag.to_vec());
        }
        Ok(params)
    }
}
