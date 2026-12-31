//! The keys a commit reaches its rows by.

use super::reached::Reached;
use base::id::Uuid;

/// The keys a commit reaches the rows of the tables that hang on something else by. One home for the question "which rows
/// belong to this commit": the seal asks it of the rows just written, the verifier asks it of the rows as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    pub(super) transaction: Uuid,
    pub(super) trigger: Uuid,
    pub(super) actions: Vec<Uuid>,
    pub(super) nodes: Vec<Uuid>,
}

impl Reach {
    /// Every key the commit reaches rows by, with what the rows hang on: read from the reach's own fields.
    pub(super) fn each(&self) -> impl Iterator<Item = (Reached, Uuid)> + '_ {
        [(Reached::Transaction, self.transaction), (Reached::Trigger, self.trigger)]
            .into_iter()
            .chain(self.actions.iter().map(|action| (Reached::Action, *action)))
            .chain(self.nodes.iter().map(|node| (Reached::Node, *node)))
    }

    pub(super) fn keys(&self, reached: &Reached) -> Vec<Uuid> {
        match reached {
            Reached::Transaction => vec![self.transaction],
            Reached::Trigger => vec![self.trigger],
            Reached::Action => self.actions.clone(),
            Reached::Node => self.nodes.clone(),
            Reached::Repeat => Vec::new(),
        }
    }
}
