//! A rule's operands as words.

use super::words::{fold_word, holder_word, operator_word, span_word, type_word};
use base::fact::FactValue;
use contract::wire::base64;
use operators::rule::{Condition, Filter, Operand, Rule};
use operators::span::Ranged;
use operators::value::Value as RuleValue;

/// A fact's value as words: its type and what it holds; bytes and decimals as the base64 of their encoding.
fn value_text(value: &FactValue) -> String {
    match value {
        FactValue::Time { 0: at, .. } => format!("time {at}"),
        FactValue::Amount { 0: minor, .. } => format!("amount {minor}"),
        FactValue::YesNo { 0: flag, .. } => format!("yes_no {flag}"),
        FactValue::Text { 0: text, .. } => format!("text {text:?}"),
        FactValue::Bytes { 0: bytes, .. } => format!("bytes {}", base64(bytes)),
        FactValue::Number { 0: number, .. } => format!("number {number}"),
        FactValue::Decimal { .. } => format!("decimal {}", base64(&value.encode())),
    }
}

/// A stated value as words.
fn stated_text(value: &RuleValue) -> String {
    match value {
        RuleValue::Fact { 0: held, .. } => value_text(held),
        RuleValue::Id { 0: unit, .. } => format!("id {unit}"),
        RuleValue::TimeSpan { 0: span, .. } => format!("time span {} to {}", span.start(), span.end()),
        RuleValue::AmountSpan { 0: span, .. } => format!("amount span {} to {}", span.start(), span.end()),
    }
}

/// Which members a filter takes, as words.
fn filter_text(filter: &Filter) -> String {
    let kind = match filter.kind() {
        Condition::Any => String::from("of any kind"),
        Condition::Only { 0: name, .. } => format!("of kind {name:?}"),
    };
    let state = match filter.state() {
        Condition::Any => String::from("in any state"),
        Condition::Only { 0: name, .. } => format!("in state {name:?}"),
    };
    format!("{kind} {state}")
}

/// An operand as words.
pub(super) fn operand_text(operand: &Operand) -> String {
    match operand {
        Operand::Fact { holder, attribute, fact_type } => format!("{} fact {attribute} of type {}", holder_word(holder.clone()), type_word(fact_type.clone())),
        Operand::Identity(holder) => format!("id of the {}", holder_word(holder.clone())),
        Operand::ActTime => String::from("the time of the act"),
        Operand::Constant(value) => format!("the value {}", stated_text(value)),
        Operand::Span { holder, start, end, span } => format!("{} span of the {} from fact {start} to fact {end}", span_word(span.clone()), holder_word(holder.clone())),
        Operand::Count(filter) => format!("how many members {}", filter_text(filter)),
        Operand::Fold { function, attribute, fact_type, filter } => format!("the {} of fact {attribute} of type {} over the members {}", fold_word(function.clone()), type_word(fact_type.clone()), filter_text(filter)),
        Operand::Present { holder, attribute } => format!("whether the {} states fact {attribute}", holder_word(holder.clone())),
        Operand::Check(rule) => format!("whether ({}) holds", rule_text(rule)),
        Operand::Stated(attribute) => format!("whether the act states fact {attribute}"),
        Operand::ActAgent => String::from("the agent of the act"),
        Operand::AgentOfEarlier { holder, attribute } => format!("the agent that last asserted fact {attribute} of the {}", holder_word(holder.clone())),
        Operand::Holding { holder, measure } => format!("what the {} holds in measure {measure}", holder_word(holder.clone())),
        Operand::Bounds { low, high } => format!("from {} to {}", stated_text(low), stated_text(high)),
    }
}

/// A rule as one line of words.
fn rule_text(rule: &Rule) -> String {
    format!("{} {} {}", operand_text(rule.left()), operator_word(rule.operator()), operand_text(rule.right()))
}
