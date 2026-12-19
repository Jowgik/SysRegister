//! The read of an act node's members.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;

impl Walls {
    /// The members of the act node `node` of the wall `by` serves, derived from the act's rows (docs/design.md, section 3).
    ///
    /// # Errors
    /// The database's refusal; `NodeUnknown` when `node` is no act node of the wall.
    pub async fn act_members(&self, by: &Writer, node: Uuid) -> Result<Vec<node::member::Member>, Refusal> {
        let mut work = self.begin(by).await?;
        let members = work.act_members(node).await;
        work.ended(members).await
    }
}
