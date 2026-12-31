//! The maker of a node takes the header that owns the node's wall and id, never the two as bare ids: the door below compiles only
//! for that signature. Read in the crate (`crates/node/src/lib.rs`), since the maker is private to it.

use crate::fact::Checked;
use crate::header::Header;
use crate::node_unit::Node;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use std::hint::black_box;

impl Checked for Fact {
    fn attribute(&self) -> Uuid {
        Self::attribute(self)
    }

    fn value(&self) -> &FactValue {
        Self::value(self)
    }
}

#[test]
fn enforced_a_node_is_begun_from_its_header() {
    let _door = black_box(|header: Header, tx: Uuid, time: i64, facts: Vec<Fact>| Node::start(header, tx, time, facts));
}
