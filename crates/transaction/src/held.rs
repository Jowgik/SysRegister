//! A transaction as a member of a node.

use crate::header::Header;
use crate::outcome::Cause;
use crate::transaction_unit::Transaction;

impl<C: Cause, M> node::link::Held for Transaction<C, M> {
    fn member(&self) -> node::member::Member {
        node::member::Member::Transaction(self.header().id())
    }
}

impl<C: Cause, M> node::link::Held for Header<C, M> {
    fn member(&self) -> node::member::Member {
        node::member::Member::Transaction(self.id())
    }
}
