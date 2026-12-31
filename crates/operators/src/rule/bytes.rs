//! A rule's form in the bytes of a kind's body.

use super::condition::{Condition, ConditionCase};
use super::declared::Rule;
use super::filter::Filter;
use super::fold::Fold;
use super::holder::Holder;
use super::operand::{Operand, OperandCase};
use super::operator::Operator;
use super::span_type::SpanType;
use crate::refusal::Refusal;
use crate::value::Value;
use base::codec::{Part, Put, Take};
use base::fact::FactType;

/// A filter as a rule's bytes hold it: its two conditions, the kind then the state, each its case's number and, for `Only`, the
/// name it takes, or, for `OneOf`, how many names it takes and each of them in their order.
impl Part for Filter {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        for condition in [self.kind(), self.state()] {
            put.number(condition.number());
            match condition {
                Condition::Only { 0: name, .. } => put.text(name),
                Condition::OneOf { 0: names, .. } => {
                    put.count(names.len());
                    for name in names {
                        put.text(name);
                    }
                }
                Condition::Any => {}
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let mut filter = Self::all();
        match ConditionCase::taken::<T>(take.number()?)? {
            ConditionCase::Only => filter = filter.of_kind(take.text()?)?,
            // No door makes a condition of several kinds.
            ConditionCase::OneOf => return Err(T::named(Refusal::ConditionUnknown, Refusal::SentConditionUnknown)),
            ConditionCase::Any => {}
        }
        match ConditionCase::taken::<T>(take.number()?)? {
            ConditionCase::Only => filter = filter.in_state(take.text()?)?,
            ConditionCase::OneOf => filter = filter.in_states_taken(take)?,
            ConditionCase::Any => {}
        }
        Ok(filter)
    }
}

impl Filter {
    /// The filter in one of the several states the front of `take` names: their count, then each name, as `put` wrote them.
    ///
    /// # Errors
    /// `Unit` with the source's refusal of a malformed body for names that are not two or more, each once and in their order: `put`
    /// writes no other, so bytes that read back give the bytes they were read from. The refusals of `Filter::in_states`.
    fn in_states_taken<'a, T: Take<'a>>(self, take: &mut T) -> Result<Self, Refusal> {
        let count = take.count()?;
        let first = take.text()?;
        let mut others: Vec<&str> = Vec::new();
        for _each in 1..count {
            others.push(take.text()?);
        }
        let filter = self.in_states(first, &others)?;
        let as_written = match filter.state() {
            Condition::OneOf(names) => names.iter().map(String::as_str).eq(std::iter::once(first).chain(others)),
            Condition::Any | Condition::Only(_) => false,
        };
        if as_written { Ok(filter) } else { Err(Refusal::Unit(T::malformed())) }
    }
}

/// An operand as a rule's bytes hold it: its case number, then each part its case holds, in its order.
impl Part for Operand {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Fact { holder, attribute, fact_type } => {
                put.number(holder.number());
                put.id(*attribute);
                put.number(fact_type.number());
            }
            Self::Identity(holder) => put.number(holder.number()),
            Self::ActTime | Self::ActAgent => {}
            Self::Constant(value) => value.put(put),
            Self::Span { holder, start, end, span } => {
                put.number(holder.number());
                put.id(*start);
                put.id(*end);
                put.number(span.number());
            }
            Self::Present { holder, attribute } | Self::AgentOfEarlier { holder, attribute } => {
                put.number(holder.number());
                put.id(*attribute);
            }
            Self::Check(rule) => rule.put(put),
            Self::Stated(attribute) => put.id(*attribute),
            Self::Holding { holder, measure } => {
                put.number(holder.number());
                put.id(*measure);
            }
            Self::Bounds { low, high } => {
                low.put(put);
                high.put(put);
            }
            Self::Count(filter) => filter.put(put),
            Self::Fold { function, attribute, fact_type, filter } => {
                put.number(function.number());
                put.id(*attribute);
                put.number(fact_type.number());
                filter.put(put);
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        match OperandCase::taken::<T>(take.number()?)? {
            OperandCase::Fact => Ok(Self::Fact {
                holder: Holder::taken::<T>(take.number()?)?,
                attribute: take.id()?,
                fact_type: FactType::from_number(take.number()?)?,
            }),
            OperandCase::Identity => Ok(Self::Identity(Holder::taken::<T>(take.number()?)?)),
            OperandCase::ActTime => Ok(Self::ActTime),
            OperandCase::Constant => Ok(Self::Constant(Value::take(take)?)),
            OperandCase::Span => Ok(Self::Span {
                holder: Holder::taken::<T>(take.number()?)?,
                start: take.id()?,
                end: take.id()?,
                span: SpanType::taken::<T>(take.number()?)?,
            }),
            OperandCase::Bounds => Ok(Self::Bounds { low: Value::take(take)?, high: Value::take(take)? }),
            OperandCase::Count => Ok(Self::Count(Filter::take(take)?)),
            OperandCase::Fold => Ok(Self::Fold {
                function: Fold::taken::<T>(take.number()?)?,
                attribute: take.id()?,
                fact_type: FactType::from_number(take.number()?)?,
                filter: Filter::take(take)?,
            }),
            OperandCase::Present => Ok(Self::Present { holder: Holder::taken::<T>(take.number()?)?, attribute: take.id()? }),
            OperandCase::Check => Ok(Self::checking(Rule::take(take)?)),
            OperandCase::Stated => Ok(Self::Stated(take.id()?)),
            OperandCase::ActAgent => Ok(Self::ActAgent),
            OperandCase::AgentOfEarlier => Ok(Self::AgentOfEarlier { holder: Holder::taken::<T>(take.number()?)?, attribute: take.id()? }),
            OperandCase::Holding => Ok(Self::Holding { holder: Holder::taken::<T>(take.number()?)?, measure: take.id()? }),
        }
    }
}

/// A rule as a kind's body holds it: its left operand, its operator's number and its right operand; read back through
/// `Rule::declared`, so bytes that name a rule no operator can judge are refused as the declaration would be.
impl Part for Rule {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        self.left().put(put);
        put.number(self.operator().number());
        self.right().put(put);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let left = Operand::take(take)?;
        let operator = Operator::taken::<T>(take.number()?)?;
        let right = Operand::take(take)?;
        Self::declared(left, operator, right)
    }
}
