//! The walk up through the nodes a node is a member of.

use super::walk::{Shape, Walk};
use crate::member::Member;
use crate::refusal::Refusal;
use crate::roster::Roster;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Roster {
    /// The nodes `node` is a member of, each once.
    fn parents(&self, node: Uuid) -> std::vec::IntoIter<Uuid> {
        match self.nodes_of(Member::Node(node)) {
            crate::roster::Joined::Ever(nodes) => nodes.iter().copied().collect::<Vec<Uuid>>().into_iter(),
            crate::roster::Joined::Never => Vec::new().into_iter(),
        }
    }

    /// Walks from `from` up through the nodes it is a member of, at most `bound` levels.
    ///
    /// # Errors
    /// `WalkTooDeep` when a path of the walk would enter a node at a level past `bound`.
    pub fn walk(&self, from: Uuid, bound: usize) -> Result<Walk, Refusal> {
        let mut reached = vec![from];
        let mut on_path = BTreeSet::from([from]);
        let mut done = BTreeSet::new();
        let mut stack = vec![(from, self.parents(from))];
        let mut deepest = 0_usize;
        let mut shape = Shape::Tree;
        let mut reentered = false;
        while let Some(top) = stack.last_mut() {
            let at = top.0;
            match top.1.next() {
                Some(next) => {
                    if on_path.contains(&next) {
                        shape = Shape::Looped;
                        if next == from {
                            reentered = true;
                        }
                    } else if !done.contains(&next) {
                        let level = stack.len();
                        if level > bound {
                            return Err(Refusal::WalkTooDeep);
                        }
                        deepest = deepest.max(level);
                        reached.push(next);
                        let _entered = on_path.insert(next);
                        stack.push((next, self.parents(next)));
                    }
                }
                None => {
                    let _left = on_path.remove(&at);
                    let _finished = done.insert(at);
                    let _popped = stack.pop();
                }
            }
        }
        Ok(Walk { reached, deepest, shape, reentered })
    }
}
