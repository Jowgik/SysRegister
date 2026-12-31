//! The makers of an act's action and of its node's row take the node itself, never its id beside the other ids: each door below
//! compiles only for that signature. Read in the crate (`crates/action/src/lib.rs`), since the makers are private to it.

use crate::action_unit::Action;
use crate::node::{Row, Used};
use crate::operation::{Called, Level};
use crate::refusal::Refusal;
use ::node::Node;
use base::fact::{Fact, Facts};
use base::id::Uuid;
use record::start::Under;
use std::hint::black_box;
use transaction::Header;
use transaction::outcome::Cause;

impl Cause for Refusal {
    fn code(&self) -> &'static str {
        Self::code(self)
    }

    fn number(&self) -> i64 {
        Self::number(self)
    }
}

#[test]
fn enforced_an_action_takes_its_node_from_the_node_itself() {
    let _door = black_box(|by: &Header<Refusal>, id: Uuid, node: &Node<Fact>, under: Under, facts: Facts| Action::parse(by, id, node, under, facts));
}

#[test]
fn enforced_an_act_nodes_row_takes_its_wall_and_id_from_the_node() {
    let _door = black_box(|node: &Node<Fact>, tx: Uuid, called: Called<()>, level: Level, used: Used| Row::of(node, tx, called, level, used));
}
