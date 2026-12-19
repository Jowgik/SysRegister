//! One limit of a grant.

use base::id::Uuid;
use operators::rule::Rule as Guard;
use std::collections::BTreeSet;

/// One limit of a grant (docs/design.md 4.3, "an amount is within a grant's limit"; 4.5: "A grant names an operation at a level"). A
/// clause narrows what the holder may do with the grant; it never widens it, and it adds no rule to the wall: the holder's act is
/// refused when it goes beyond a clause, and an act within every clause is judged by the same kinds, rules and sums as any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clause {
    /// Every unit the act touches is of the kind named (the kind's name; its version is whatever is in force).
    Kind(String),
    /// Every fact the act states, of a unit or a node, is one of these attributes.
    Fields(BTreeSet<Uuid>),
    /// The rule holds for every unit the act starts or changes, over its facts as they stand after the act (the rule the operators
    /// judge for a kind: a state guard such as "state is open").
    Holds(Guard),
    /// The act moves at most `at_most` minor units of `measure`, in all its paths.
    Moves {
        /// The measure limited.
        measure: Uuid,
        /// The most the act moves in it.
        at_most: i64,
    },
}
