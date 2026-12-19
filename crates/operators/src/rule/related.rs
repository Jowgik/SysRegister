//! The decision of how a rule's sides relate.

use super::declared::Rule;
use super::holder::Holder;
use super::operand::Operand;
use super::operator::Operator;
use super::relation::Relation;
use crate::refusal::Refusal;

impl Rule {
    /// How `left operator right` relates its sides: by the operator, when neither side reads a peer and the operator admits
    /// them; pairwise, for a span of a member disjoint from the same span of its peer.
    pub(super) fn relation(left: &Operand, operator: Operator, right: &Operand) -> Result<Relation, Refusal> {
        if !left.reads_peer() && !right.reads_peer() {
            operator.admits(left, right)?;
            return Ok(Relation::By(operator));
        }
        if let (Operand::Span { holder: Holder::Member, span: member, .. }, Operator::Disjoint, Operand::Span { holder: Holder::Peer, span: peer, .. }) = (left, operator, right)
            && member == peer
        {
            return Ok(Relation::Pairwise);
        }
        Err(Refusal::NodeRuleNeedsMemberSpan)
    }
}
