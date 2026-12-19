//! The atoms a caller can hold.

use super::held::Held;
use super::meeting::Meeting;
use crate::header::Header as NodeHeader;
use crate::member::Member;
use crate::node_unit::Node;
use base::id::Uuid;
use record::start::Start;
use record::state::VersionRow;

impl<M> Held for Start<M> {
    fn member(&self) -> Member {
        Member::Record(self.unit())
    }
}

impl<M> Held for VersionRow<M> {
    fn member(&self) -> Member {
        Member::Record(self.unit())
    }
}

impl<F, M> Held for Node<F, M> {
    fn member(&self) -> Member {
        Member::Node(self.header().id())
    }
}

impl<M> Held for NodeHeader<M> {
    fn member(&self) -> Member {
        Member::Node(self.id())
    }
}

impl<F, M> Meeting for Node<F, M> {
    fn node(&self) -> Uuid {
        self.header().id()
    }
}

impl<M> Meeting for NodeHeader<M> {
    fn node(&self) -> Uuid {
        self.id()
    }
}
