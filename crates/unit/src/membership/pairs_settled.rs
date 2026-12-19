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
        match self.pairs {
            Pairs::Any => Ok(()),
            Pairs::Once => Self::pairs_distinct(nodes),
        }
    }

    /// No pair of members is in two of `nodes`: each pair a key of one set.
    fn pairs_distinct<'a>(nodes: impl Iterator<Item = &'a Node>) -> Result<(), Refusal> {
        let mut seen: BTreeSet<(Uuid, Uuid)> = BTreeSet::new();
        for node in nodes {
            let mut rest = node.members.keys();
            while let Some(first) = rest.next() {
                for second in rest.clone() {
                    if !seen.insert((*first, *second)) {
                        return Err(Refusal::PairRepeated);
                    }
                }
            }
        }
        Ok(())
    }
}
