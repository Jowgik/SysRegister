//! The read of memberships as the database holds them.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;

impl Walls {
    /// The memberships of `nodes` and of the (node, member) pairs given as the database holds them, each by a keyed read of its
    /// last row (docs/design.md, section 3: "Current members and count are keyed reads"), for a reader outside the writer.
    ///
    /// # Errors
    /// The database's refusal, or the node unit's refusal of a stored row.
    pub async fn roster(&self, by: &Writer, nodes: &[Uuid], pairs: &[(Uuid, node::member::Member)]) -> Result<node::roster::Roster, Refusal> {
        // A node whose stored members form a nesting loop is held out and named, never read: a read of it refuses with the node
        // atom's own code, and every other node reads (docs/design.md section 11; founder-rulings.md#place, "A").
        let looped = by.looped().await?;
        if nodes.iter().chain(pairs.iter().map(|(node, _member)| node)).any(|node| looped.contains(node)) {
            return Err(Refusal::Node(node::refusal::Refusal::NodeLoop));
        }
        let mut work = self.begin(by).await?;
        let roster = work.roster_of(nodes, pairs).await;
        work.ended(roster).await
    }
}
