//! The runs of numbers the membership rows keep across the wall's commits.

use super::grouped::Grouped;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use seal::verify::Finding;
use seal::verify::Run;
use std::collections::BTreeSet;

impl Rows {
    /// The runs of numbers the membership rows keep across the commits (docs/design.md, section 3): the sequence of each
    /// (node, member), and the place and the count after of each node. A row is held to the row before it as stored, so one
    /// break names one commit and does not name the commits after it.
    pub(super) fn runs(&self, wall: Uuid, walked: &[(i64, Uuid)]) -> Result<BTreeSet<Finding<Refusal>>, Refusal> {
        // The node unit states the runs (`Roster::next`); the walk takes each row in as stored (`Roster::stand`).
        let mut roster = node::roster::Roster::empty(wall);
        let mut broken = BTreeSet::new();
        for (commit, tx) in walked {
            let mut rows = self.memberships.under(tx)?.to_vec();
            rows.sort_by_key(node::change::Change::<Read>::line);
            for row in rows {
                let next = roster.next(row.node(), row.member(), row.step())?;
                for (broke, run) in [
                    (row.sequence() != next.sequence(), Run::Sequence),
                    (row.place() != next.place(), Run::Place),
                    (row.count_after() != next.count_after(), Run::CountAfter),
                ] {
                    if broke {
                        let _named = broken.insert(Finding::<Refusal>::MembershipRunBroken { commit: *commit, run });
                    }
                }
                roster.stand(&row);
            }
        }
        Ok(broken)
    }
}
