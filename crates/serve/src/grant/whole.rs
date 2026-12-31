//! The proving of a reader of the whole wall.

use super::reader::Reader;
use crate::{Front, Opened};
use contract::refusal::Refusal;
use trigger::claim::Received;

impl Front {
    /// The read proven, of a reader whose read grant reaches the whole wall: the one door of every route whose answer is the wall's own and
    /// no unit's, as its acts, its counts, its endpoints, its runs and its grants are (design.md 4.5: "Read rights are grants in the
    /// record"). Any grant of the wall lets an agent in by `proven`, so a route that answers for the whole wall and asked no more told an
    /// agent that may only start a unit every act of the others.
    ///
    /// # Errors
    /// As `proven`; the node unit's `NotGranted` for a reader with no read grant, or one that reaches less than the wall.
    pub(crate) async fn proven_whole(&self, opened: &Opened, received: &Received) -> Result<Reader, Refusal> {
        // A reader of the whole wall is judged by its read grant's reach, so the operation proven here is Read and no other.
        let reader = self.proven(opened, received, &action::operation::Operation::Read).await?;
        if reader.scope(Vec::new()).await?.reaches_wall() { Ok(reader) } else { Err(Refusal::Node(node::refusal::Refusal::NotGranted)) }
    }
}
