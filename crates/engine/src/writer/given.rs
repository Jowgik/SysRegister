//! Names the grants an act gives.

use super::applying::Applying;
use crate::command::{Content, Keying};
use crate::grant::Created;
use crate::memory::Memory;
use base::id::Uuid;
use node::change::Step;

impl Applying {
    /// The grants an act by `agent` gives (docs/design.md 4.5), each with the scope its node is stored within: those of the grant
    /// nodes it joins a member to, and, for each key it begins naming another agent, every grant that agent holds, since whoever
    /// holds the key's secret signs as that agent. A key an agent begins for itself gives nothing new. The gate holds each to the
    /// grants the act's agent holds (`Created::within`).
    pub(super) fn given(memory: &Memory, content: &Content, agent: Uuid) -> Vec<Created> {
        let joined = content
            .links()
            .steps()
            .into_iter()
            .filter(|(_member, _node, step)| *step == Step::Join)
            .filter_map(|(_member, node, _step)| memory.grants(node));
        let keyed = content
            .keyings()
            .iter()
            .filter_map(|keying| match keying {
                Keying::Begin(public) | Keying::Named { public, meta: _ } if public.agent() != agent => Some(public.agent()),
                Keying::Begin(_own) | Keying::Named { public: _own, meta: _ } => None,
                Keying::End(_ended) => None,
            })
            .flat_map(|named| memory.held_by(named).into_values());
        joined.chain(keyed).map(|row| Created::of(row.operation(), row.scope().clone())).collect()
    }
}
