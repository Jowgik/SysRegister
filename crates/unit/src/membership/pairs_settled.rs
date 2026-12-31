//! Nodes judged by the pair rule a membership kind declares.

use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::membership::pairs::Pairs;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Membership {
    /// The pair uniqueness the kind declares over `nodes`: `Pairs::Once` refuses a pair repeated across two of them.
    pub(super) fn pairs_settled<'a>(&self, nodes: impl Iterator<Item = &'a Node>) -> Result<(), Refusal> {
        self.pairs_held(nodes.map(|node| node.members.keys().copied()))
    }

    /// The pair uniqueness the kind declares over nodes given by the ids of their members alone.
    pub(super) fn pairs_held<M: Iterator<Item = Uuid> + Clone>(&self, nodes: impl Iterator<Item = M>) -> Result<(), Refusal> {
        match self.pairs {
            Pairs::Any => Ok(()),
            Pairs::Once => Self::pairs_distinct(nodes),
        }
    }

    /// No pair of members is in two of `nodes`: each pair a key of one set.
    fn pairs_distinct<M: Iterator<Item = Uuid> + Clone>(nodes: impl Iterator<Item = M>) -> Result<(), Refusal> {
        let mut seen: BTreeSet<(Uuid, Uuid)> = BTreeSet::new();
        for mut rest in nodes {
            while let Some(first) = rest.next() {
                for second in rest.clone() {
                    if !seen.insert((first, second)) {
                        return Err(Refusal::PairRepeated);
                    }
                }
            }
        }
        Ok(())
    }
}
