//! What one side of a rule is.

use super::declared::Rule;
use super::filter::Filter;
use super::fold::Fold;
use super::holder::Holder;
use super::span_type::SpanType;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::FactType;
use base::id::Uuid;

/// What one side of a rule is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    /// A fact of the unit or of a member, by its attribute and its declared type.
    Fact {
        /// Whose fact.
        holder: Holder,
        /// Its attribute.
        attribute: Uuid,
        /// The type the stored value must have.
        fact_type: FactType,
    },
    /// The id of the unit or of the member.
    Identity(Holder),
    /// The time of the act.
    ActTime,
    /// A stated constant.
    Constant(Value),
    /// A span made of two facts of one holder: its start and its end.
    Span {
        /// Whose facts.
        holder: Holder,
        /// The attribute of the fact that starts the span.
        start: Uuid,
        /// The attribute of the fact that ends it.
        end: Uuid,
        /// Time or amount.
        span: SpanType,
    },
    /// How many members of the node the filter takes; none is 0.
    Count(Filter),
    /// The sum, the minimum or the maximum of one fact over the members the filter takes.
    Fold {
        /// Which fold.
        function: Fold,
        /// The attribute every member's fact has.
        attribute: Uuid,
        /// The type the stored values must have: an amount or a number for a sum, a time, an amount or a number for the others.
        fact_type: FactType,
        /// Which members.
        filter: Filter,
    },
    /// Whether the holder states the fact at all: yes or no.
    Present {
        /// Whose fact.
        holder: Holder,
        /// Its attribute.
        attribute: Uuid,
    },
    /// Whether a rule holds: yes when it does, no when it is refused. An error of the inner rule is the error of this operand.
    Check(Box<Rule>),
    /// Whether the act states the fact of the unit: yes or no.
    Stated(Uuid),
    /// The agent of the act.
    ActAgent,
    /// The agent of the act that last asserted the fact before this act.
    AgentOfEarlier {
        /// Whose fact.
        holder: Holder,
        /// Its attribute.
        attribute: Uuid,
    },
    /// What the holder holds in a measure, as the act leaves it.
    Holding {
        /// Whose holding.
        holder: Holder,
        /// The measure.
        measure: Uuid,
    },
    /// The two stated bounds of a `between`, included.
    Bounds {
        /// The lowest value that is within.
        low: Value,
        /// The highest value that is within.
        high: Value,
    },
}

// An operand's number in a rule's bytes, given once and never moved.
base::numbered!(
    data Operand, number, OperandCase, Refusal::OperandUnknown | SentOperandUnknown,
    Operand::Fact { .. } = 1 as Fact,
    Operand::Identity(_) = 2 as Identity,
    Operand::ActTime = 3 as ActTime,
    Operand::Constant(_) = 4 as Constant,
    Operand::Span { .. } = 5 as Span,
    Operand::Bounds { .. } = 6 as Bounds,
    Operand::Count(_) = 7 as Count,
    Operand::Fold { .. } = 8 as Fold,
    Operand::Present { .. } = 9 as Present,
    Operand::Check(_) = 10 as Check,
    Operand::Stated(_) = 11 as Stated,
    Operand::ActAgent = 12 as ActAgent,
    Operand::AgentOfEarlier { .. } = 13 as AgentOfEarlier,
    Operand::Holding { .. } = 14 as Holding,
);

impl Operand {
    /// The operand that is whether `rule` holds. The rule is held behind one indirection, since an operand holds a rule and a rule
    /// holds operands: a recursive type has no size without it, and this is the one place the indirection is made.
    #[must_use]
    pub fn checking(rule: Rule) -> Self {
        Self::Check(Box::new(rule))
    }
}
