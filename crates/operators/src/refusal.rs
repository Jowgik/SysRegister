//! Every refusal an operator gives: one variant and one code per cause (JG1300 to JG1349), and the refusals of the abstract
//! unit passed up as they are. A refusal is a value, never a panic and never a string.

use base::refusal::Refusal as UnitRefusal;
use base::words::{Said, Words};

/// Why an operator refused, or why a rule or a span could not be made.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused (a time before 1970, the lowest amount, a text or bytes past its limit, an id not version 7).
    Unit(UnitRefusal),
    /// `equal` refused: the operands differ.
    MustBeEqual,
    /// `not_equal` refused: the operands are equal.
    MustDiffer,
    /// `less_than` refused: the left is not below the right.
    MustBeLess,
    /// `less_than_or_equal` refused: the left is above the right.
    MustBeLessOrEqual,
    /// `greater_than` refused: the left is not above the right.
    MustBeGreater,
    /// `greater_than_or_equal` refused: the left is below the right.
    MustBeGreaterOrEqual,
    /// `between` refused: the value is outside the bounds, which are inclusive.
    MustBeBetween,
    /// `overlaps` refused: the two spans share no moment or amount.
    MustOverlap,
    /// `disjoint` refused: the two spans overlap.
    MustBeDisjoint,
    /// `contains` refused: the left span does not hold the right span or point.
    MustContain,
    /// `adjacent` refused: the two spans do not meet end to start.
    MustBeAdjacent,
    /// `no_two_overlap` refused: two members of the node hold overlapping spans.
    MembersOverlap,
    /// A span ends at or before its start.
    SpanNotAscending,
    /// The low bound of a `between` is above its high bound.
    BoundsNotAscending,
    /// The operator is not defined for the type of its operands.
    OperatorNotForType,
    /// The two operands of a rule are of different types, or a span's two facts are not of the span's point type.
    OperandTypesDiffer,
    /// A bounds operand stands anywhere but the right of `between`, or `between` has no bounds on its right.
    BoundsMisplaced,
    /// The fact an operand names is not among the facts it is read from.
    FactMissing,
    /// A stored fact is of another type than its operand declares.
    FactTypeWrong,
    /// A peer is read anywhere but as the span on the right of `disjoint` against a member's span of the same type.
    NodeRuleNeedsMemberSpan,
    /// A stored operator number names no operator.
    OperatorUnknown,
    /// A sum over the members of a node is past the range of an integer.
    SumOverflows,
    /// A minimum or a maximum is asked over no member.
    NoMembers,
    /// A sum, a minimum or a maximum is declared over a type it cannot fold.
    FoldNotForType,
    /// `implies` refused: the left holds and the right does not.
    MustImply,
    /// A rule reads what the act states or who acts, and the context it is judged in was given no act.
    ActNotGiven,
    /// No earlier act asserted the fact an operand reads the agent of.
    NoEarlierAct,
    /// A rule reads a holding, and the context it is judged in was given no holdings.
    HoldingsNotGiven,
    /// The holding an operand names is not among the holdings it is read from.
    HoldingMissing,
    /// A stored holder number names no holder.
    HolderUnknown,
    /// A stored span type number names no span type.
    SpanTypeUnknown,
    /// A stored fold number names no fold.
    FoldUnknown,
    /// A count over the members of a node is past the range of an integer.
    CountOverflows,
    /// A rule reads the node a unit is in, its facts or its members, and the context it is judged in was given no node.
    NodeNotGiven,
    /// A rule reads the unit judged, its id or its facts, and the context it is judged in was given no unit (`Context::of_no_unit`).
    UnitNotGiven,
    /// A rule reads the member, its id or its facts, and the context it is judged in was given no member.
    MemberNotGiven,
    /// A stored operand number names no operand.
    OperandUnknown,
    /// A stored value number names no value.
    ValueUnknown,
    /// A stored condition number names no condition.
    ConditionUnknown,
    /// A rule a caller sent carries an operator number that names no operator.
    SentOperatorUnknown,
    /// A rule a caller sent carries a holder number that names no holder.
    SentHolderUnknown,
    /// A rule a caller sent carries a range type number that names no range type.
    SentSpanTypeUnknown,
    /// A rule a caller sent carries a fold number that names no fold.
    SentFoldUnknown,
    /// A rule a caller sent carries an operand number that names no operand.
    SentOperandUnknown,
    /// A rule a caller sent carries a value number that names no value.
    SentValueUnknown,
    /// A rule a caller sent carries a condition number that names no condition, or several kinds, which no door makes.
    SentConditionUnknown,
}

base::coded! {
    Refusal passes [Unit = 1]
    MustBeEqual = base::Code::MustBeEqual,
    MustDiffer = base::Code::MustDiffer,
    MustBeLess = base::Code::MustBeLess,
    MustBeLessOrEqual = base::Code::MustBeLessOrEqual,
    MustBeGreater = base::Code::MustBeGreater,
    MustBeGreaterOrEqual = base::Code::MustBeGreaterOrEqual,
    MustBeBetween = base::Code::MustBeBetween,
    MustOverlap = base::Code::MustOverlap,
    MustBeDisjoint = base::Code::MustBeDisjoint,
    MustContain = base::Code::MustContain,
    MustBeAdjacent = base::Code::MustBeAdjacent,
    MembersOverlap = base::Code::MembersOverlap,
    SpanNotAscending = base::Code::SpanNotAscending,
    BoundsNotAscending = base::Code::BoundsNotAscending,
    OperatorNotForType = base::Code::OperatorNotForType,
    OperandTypesDiffer = base::Code::OperandTypesDiffer,
    BoundsMisplaced = base::Code::BoundsMisplaced,
    FactMissing = base::Code::OperatorFactMissing,
    FactTypeWrong = base::Code::FactTypeWrong,
    NodeRuleNeedsMemberSpan = base::Code::NodeRuleNeedsMemberSpan,
    OperatorUnknown = base::Code::OperatorUnknown,
    SumOverflows = base::Code::SumOverflows,
    NoMembers = base::Code::NoMembers,
    FoldNotForType = base::Code::FoldNotForType,
    MustImply = base::Code::MustImply,
    ActNotGiven = base::Code::ActNotGiven,
    NoEarlierAct = base::Code::NoEarlierAct,
    HoldingsNotGiven = base::Code::HoldingsNotGiven,
    HoldingMissing = base::Code::HoldingMissing,
    HolderUnknown = base::Code::HolderUnknown,
    SpanTypeUnknown = base::Code::SpanTypeUnknown,
    FoldUnknown = base::Code::FoldUnknown,
    CountOverflows = base::Code::CountOverflows,
    NodeNotGiven = base::Code::NodeNotGiven,
    OperandUnknown = base::Code::OperandUnknown,
    ValueUnknown = base::Code::ValueUnknown,
    ConditionUnknown = base::Code::ConditionUnknown,
    UnitNotGiven = base::Code::UnitNotGiven,
    MemberNotGiven = base::Code::MemberNotGiven,
    SentOperatorUnknown = base::Code::SentOperatorUnknown,
    SentHolderUnknown = base::Code::SentHolderUnknown,
    SentSpanTypeUnknown = base::Code::SentSpanTypeUnknown,
    SentFoldUnknown = base::Code::SentFoldUnknown,
    SentOperandUnknown = base::Code::SentOperandUnknown,
    SentValueUnknown = base::Code::SentValueUnknown,
    SentConditionUnknown = base::Code::SentConditionUnknown,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::MustBeEqual => Said::Own(Words::new("The rule that two values must be equal failed: the values differ.", "Change the value or the rule so the values are equal.")),
            Self::MustDiffer => Said::Own(Words::new("The rule that two values must differ failed: the values are equal.", "Change the value or the rule so the values differ.")),
            Self::MustBeLess => Said::Own(Words::new("The rule that the left value must be less than the right failed.", "Change the value or the rule so the left value is less than the right.")),
            Self::MustBeLessOrEqual => Said::Own(Words::new("The rule that the left value must be less than or equal to the right failed.", "Change the value or the rule so the left value is at most the right.")),
            Self::MustBeGreater => Said::Own(Words::new("The rule that the left value must be greater than the right failed.", "Change the value or the rule so the left value is greater than the right.")),
            Self::MustBeGreaterOrEqual => Said::Own(Words::new("The rule that the left value must be greater than or equal to the right failed.", "Change the value or the rule so the left value is at least the right.")),
            Self::MustBeBetween => Said::Own(Words::new("The rule that a value must lie between two bounds failed.", "Change the value or the bounds so the value lies inside them.")),
            Self::MustOverlap => Said::Own(Words::new("The rule that two ranges must overlap failed: they share no point.", "Change the range or the rule so they overlap.")),
            Self::MustBeDisjoint => Said::Own(Words::new("The rule that two ranges must not overlap failed: they overlap.", "Change the range or the rule so they do not overlap.")),
            Self::MustContain => Said::Own(Words::new("The rule that the left range must contain the right failed.", "Change the range or the rule so the left contains the right.")),
            Self::MustBeAdjacent => Said::Own(Words::new("The rule that two ranges must meet end to start failed.", "Change the range or the rule so they meet end to start.")),
            Self::MembersOverlap => Said::Own(Words::new("Two members of the node hold overlapping ranges, which the rule refuses.", "Change one member's range so they do not overlap.")),
            Self::SpanNotAscending => Said::Own(Words::new("A range ends at or before its start.", "Send a range whose end is after its start.")),
            Self::BoundsNotAscending => Said::Own(Words::new("A between rule's low bound is above its high bound.", "Put the low bound at or below the high bound.")),
            Self::OperatorNotForType => Said::Own(Words::new("The operator is not defined for the type of its operands.", "Use an operator the operand type allows.")),
            Self::OperandTypesDiffer => Said::Own(Words::new("Two operands of a rule have different types, or a range's two facts are not of its point type.", "Use operands of the same type.")),
            Self::BoundsMisplaced => Said::Own(Words::new("A bounds operand stands anywhere but on the right of between, or between has no bounds on its right.", "Put both bounds on the right of between.")),
            Self::FactMissing => Said::Own(Words::new("A rule names a fact that is not among the facts it reads.", "Name a fact the unit or kind holds.")),
            Self::FactTypeWrong => Said::Own(Words::new("A stored fact is of another type than its operand declares.", "Check the fact's type against the rule.")),
            Self::NodeRuleNeedsMemberSpan => Said::Own(Words::new("A rule reads a peer anywhere but as the right-hand range of disjoint against a member's range of the same type.", "Write the rule as a member's range disjoint from the peer's range.")),
            Self::OperatorUnknown => Said::Own(Words::new("A stored operator number names no operator.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::SumOverflows => Said::Own(Words::new("A sum over a node's members is past the range of an integer.", "Use smaller values or fewer members.")),
            Self::NoMembers => Said::Own(Words::new("A minimum or maximum is asked over a node with no members.", "Add members to the node before this rule runs.")),
            Self::FoldNotForType => Said::Own(Words::new("A sum, minimum or maximum is declared over a type it cannot fold.", "Use a type the fold supports, or change the fold.")),
            Self::MustImply => Said::Own(Words::new("The rule that the left condition implies the right failed: the left holds and the right does not.", "Change the value or the rule so the right holds when the left does.")),
            Self::ActNotGiven => Said::Own(Words::new("A rule reads what the act states or who acts, and no act was given to judge it.", "Report it to the operator; the rule needs an act to judge.")),
            Self::NoEarlierAct => Said::Own(Words::new("No earlier act recorded the agent that a rule reads.", "Send the act after one that records the agent, or check the rule.")),
            Self::HoldingsNotGiven => Said::Own(Words::new("A rule reads a holding, and no holdings were given to judge it.", "Report it to the operator; the rule needs the holdings to judge.")),
            Self::HoldingMissing => Said::Own(Words::new("A rule names a holding that is not among the holdings it reads.", "Check the unit and measure the rule names.")),
            Self::HolderUnknown => Said::Own(Words::new("A stored holder number names no holder.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::SpanTypeUnknown => Said::Own(Words::new("A stored range type number names no range type.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::FoldUnknown => Said::Own(Words::new("A stored fold number names no fold.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CountOverflows => Said::Own(Words::new("A count over a node's members is past the range of an integer.", "Use fewer members.")),
            Self::NodeNotGiven => Said::Own(Words::new("A rule reads the node a unit is in, its facts or its members, and no node was given to judge it.", "Report it to the operator; the rule needs a node to judge.")),
            Self::OperandUnknown => Said::Own(Words::new("A stored operand number names no operand.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ValueUnknown => Said::Own(Words::new("A stored value number names no value.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ConditionUnknown => Said::Own(Words::new("A stored condition number names no condition.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::SentOperatorUnknown => Said::Own(Words::new("A rule sent carries an operator number that names no operator.", "Send the number of an operator, 1 (equal) to 11 (adjacent) or 13 (implies).")),
            Self::SentHolderUnknown => Said::Own(Words::new("A rule sent carries a holder number that names no holder.", "Send 1 for the unit, 2 for the member, 3 for the node or 4 for a peer.")),
            Self::SentSpanTypeUnknown => Said::Own(Words::new("A rule sent carries a range type number that names no range type.", "Send 1 for a range of time or 2 for a range of amounts.")),
            Self::SentFoldUnknown => Said::Own(Words::new("A rule sent carries a fold number that names no fold.", "Send 1 for the sum, 2 for the minimum, 3 for the maximum or 4 for the distinct count.")),
            Self::SentOperandUnknown => Said::Own(Words::new("A rule sent carries an operand number that names no operand.", "Send the rule's bytes as the SDK encodes them, each operand under its own number.")),
            Self::SentValueUnknown => Said::Own(Words::new("A rule sent carries a value number that names no value.", "Send 1 for a fact's value, 2 for an id, 3 for a range of time or 4 for a range of amounts.")),
            Self::SentConditionUnknown => Said::Own(Words::new("A rule sent carries a condition number that names no condition its filter takes.", "Send 1 for any or 2 for one name; a filter's state also takes 3 for several names.")),
            Self::UnitNotGiven => Said::Own(Words::new("A rule reads the unit judged, its id or its facts, and no unit was given to judge it.", "Report it to the operator; the rule needs a unit to judge.")),
            Self::MemberNotGiven => Said::Own(Words::new("A rule reads the member, its id or its facts, and no member was given to judge it.", "Report it to the operator; the rule needs a member to judge.")),
        }
    }
}

/// The abstract unit's refusal passed up whole, as `Unit`: the codec's `BodyMalformed` of a rule's bytes among them.
impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}
