//! What can relate the two sides of a rule.

use super::operator::Operator;

/// How a rule relates its two sides: by its operator, or as the rule that holds for every two members of a node (a span of a
/// member disjoint from the same span of its peer). Decided once, by `Rule::declared`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Relation {
    /// The operator, judged between the two sides.
    By(Operator),
    /// Every two members' spans are disjoint.
    Pairwise,
}
