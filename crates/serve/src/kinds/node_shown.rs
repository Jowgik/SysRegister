//! The body of a kind of nodes, as the route shows it.

use super::answers::{CountAnswer, NodeAnswer, PairAnswer};
use super::naming::Naming;
use super::rules_shown::rules_of;
use super::words::access_word;
use contract::refusal::Refusal;
use contract::wire::counted;
use unit::membership::{Count, Direction, Duplicates, Membership, Pairs, Top};

impl CountAnswer {
    /// The count `count`.
    fn of(count: &Count) -> Result<Self, Refusal> {
        let highest = match count.highest() {
            Top::Unbounded => None,
            Top::AtMost(most) => Some(counted(most)?),
        };
        Ok(Self { lowest: counted(count.lowest())?, highest })
    }
}

impl NodeAnswer {
    /// The body of the membership kind `kind`, read through its own readers, each rule and state borrowed.
    pub(super) fn of(kind: &Membership, naming: &Naming<'_>) -> Result<Self, Refusal> {
        let mut counts = Vec::new();
        for (node_state, member_state, per_node, per_member) in kind.counts() {
            counts.push(PairAnswer { node_state: String::from(node_state), member_state: String::from(member_state), per_node: CountAnswer::of(per_node)?, per_member: CountAnswer::of(per_member)? });
        }
        Ok(Self {
            access: String::from(access_word(&kind.access())),
            state: kind.state().to_string(),
            node_states: kind.node_states().iter().map(|state| String::from(state.as_str())).collect(),
            member_states: kind.member_states().iter().map(|state| String::from(state.as_str())).collect(),
            counts,
            pairs: String::from(match kind.pairs() {
                Pairs::Any => "any",
                Pairs::Once => "once",
            }),
            duplicates: String::from(match kind.duplicates() {
                Duplicates::Allowed => "allowed",
                Duplicates::Refused => "refused",
            }),
            direction: String::from(match kind.direction() {
                Direction::Flat => "flat",
                Direction::Nested(_inner) => "nested",
            }),
            inner: match kind.direction() {
                Direction::Flat => None,
                Direction::Nested(inner) => Some(inner),
            },
            rules: rules_of(kind.node_rules(), naming),
        })
    }
}
