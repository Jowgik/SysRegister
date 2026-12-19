//! The one leaf of a transaction's membership changes.

use super::changes::Changes;
use crate::refusal::Refusal;
use base::leaf::{Domain, Field};

const LIST_TAG: &str = "memberships";

impl<M> Changes<M> {
    /// The one leaf of all the changes: the count, then each change's leaf in line order. The transaction's own leaf
    /// takes it as one field.
    ///
    /// # Errors
    /// `CountOverflow`; a refusal of the abstract unit.
    pub fn leaf(&self) -> Result<[u8; 32], Refusal> {
        let count = i64::try_from(self.items.len()).map_err(|_beyond| Refusal::CountOverflow)?;
        let mut fields = vec![Field::Text(LIST_TAG.into()), Field::Id(self.wall), Field::Id(self.transaction), Field::Int(count)];
        fields.extend(self.items.iter().map(|change| Field::Leaf(change.leaf)));
        Ok(Domain::Transaction.leaf(&fields)?)
    }
}
