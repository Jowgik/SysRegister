//! An action as a member of a node.

use crate::action_unit::Action;

impl<M> ::node::link::Held for Action<M> {
    fn member(&self) -> ::node::member::Member {
        ::node::member::Member::Action(self.id())
    }
}
