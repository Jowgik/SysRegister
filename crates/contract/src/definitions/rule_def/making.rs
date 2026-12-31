//! Makes the rule the file writes.

use crate::definitions::Fault;
use crate::definitions::rule_def::listing::held;
use crate::definitions::rule_def::rule_file::{OperandFile, RuleFile};
use crate::names::Names;
use base::fact::FactType;
use operators::rule::{Holder, Operand, Rule, SpanType};
use std::collections::BTreeMap;
use unit::refusal::Refusal as KindRefusal;

/// The span a fact of `fact_type` starts or ends: a time span or an amount span, and no other type.
const fn span_of(fact_type: &FactType) -> Option<SpanType> {
    match fact_type {
        FactType::Time => Some(SpanType::Time),
        FactType::Amount => Some(SpanType::Amount),
        FactType::YesNo | FactType::Text | FactType::Bytes | FactType::Number | FactType::Decimal => None,
    }
}

impl OperandFile {
    /// The operand, every fact it names one the kind lists.
    ///
    /// # Errors
    /// `RuleFactUnknown` for a fact the kind does not list; `RuleSpanTypes` for a span whose two facts are not both times or both
    /// amounts; the naming's fault for a measure; a value's parser's refusal; the inner rule's refusal for a check; the abstract unit's
    /// refusal of a name a count's filter gives.
    fn operand(&self, facts: &BTreeMap<&str, FactType>, names: &Names) -> Result<Operand, Fault> {
        Ok(match self {
            Self::Fact(name) => {
                let (attribute, fact_type) = held(facts, names, name)?;
                Operand::Fact { holder: Holder::Unit, attribute, fact_type }
            }
            Self::Present(name) => Operand::Present { holder: Holder::Unit, attribute: held(facts, names, name)?.0 },
            Self::Stated(name) => Operand::Stated(held(facts, names, name)?.0),
            Self::AgentOfEarlier(name) => Operand::AgentOfEarlier { holder: Holder::Unit, attribute: held(facts, names, name)?.0 },
            Self::Span { start, end } => {
                let (first, first_type) = held(facts, names, start)?;
                let (last, last_type) = held(facts, names, end)?;
                let span = span_of(&first_type).filter(|span| Some(span.clone()) == span_of(&last_type)).ok_or(Fault::RuleSpanTypes)?;
                Operand::Span { holder: Holder::Unit, start: first, end: last, span }
            }
            Self::Holding(measure) => Operand::Holding { holder: Holder::Unit, measure: names.measure(measure).map_err(|refused| refused.fault())? },
            Self::Identity => Operand::Identity(Holder::Unit),
            Self::ActTime => Operand::ActTime,
            Self::ActAgent => Operand::ActAgent,
            Self::Value(value) => Operand::Constant(value.value()?),
            Self::Bounds { low, high } => Operand::Bounds { low: low.value()?, high: high.value()? },
            Self::Check(rule) => Operand::Check(Box::new(rule.rule(facts, names)?)),
            Self::NodeFact(name) => {
                let (attribute, fact_type) = held(facts, names, name)?;
                Operand::Fact { holder: Holder::Node, attribute, fact_type }
            }
            Self::Count(filter) => Operand::Count(filter.filter()?),
            Self::Fold(fold) => {
                let fact_type = fold.kind.fact_type().ok_or(Fault::ShapeWrong)?;
                let attribute = names.attribute(&fold.attribute).map_err(|refused| refused.fault())?;
                Operand::Fold { function: fold.function.fold(), attribute, fact_type, filter: fold.filter.filter()? }
            }
        })
    }
}

impl RuleFile {
    /// The rule, made by the operators crate's one door from the kind's facts `facts`.
    ///
    /// # Errors
    /// An operand's fault; `Kind` with the operators crate's refusal when the operator does not apply to the operands' type, the two
    /// sides differ in type, or bounds stand anywhere but the right of a `between`.
    pub fn rule(&self, facts: &BTreeMap<&str, FactType>, names: &Names) -> Result<Rule, Fault> {
        let left = self.left.operand(facts, names)?;
        let right = self.right.operand(facts, names)?;
        Rule::declared(left, self.operator.operator(), right).map_err(|refused| Fault::Kind(KindRefusal::from(refused)))
    }
}
