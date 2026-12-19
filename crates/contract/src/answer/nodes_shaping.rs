//! Shapes a node a unit is in from the unit's last row of it.

use crate::answer::members_shaping::joins;
use crate::answer::nodes::NodeStandingAnswer;
use base::mark::Read as Marked;
use node::Header;
use node::change::Change;

impl NodeStandingAnswer {
    /// The node `header`, which the row `last` is a unit's last of, made at `time`.
    #[must_use]
    pub fn of(header: &Header<Marked>, last: &Change<Marked>, time: i64) -> Self {
        Self {
            node: header.id().to_string(),
            kind: String::from(header.under().name()),
            version: header.under().version(),
            joined: joins(last.step()),
            transaction: last.transaction().to_string(),
            time,
            sequence: last.sequence(),
        }
    }
}
