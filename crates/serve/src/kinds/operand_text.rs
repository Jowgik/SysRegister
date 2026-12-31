//! A rule's operands as words.

use super::words::{fold_word, holder_word, operator_word, span_word, type_word};
use base::fact::FactValue;
use contract::wire::base64;
use operators::rule::{Condition, Filter, Operand, Rule, SpanType};
use operators::span::Ranged;
use operators::value::Value as RuleValue;

/// A fact's value as words: its type and what it holds; bytes and decimals as the base64 of their encoding.
fn value_text(value: &FactValue) -> String {
    let word = type_word(&value.fact_type());
    match value {
        FactValue::Time { 0: at, .. } => format!("{word} {at}"),
        FactValue::Amount { 0: minor, .. } => format!("{word} {minor}"),
        FactValue::YesNo { 0: flag, .. } => format!("{word} {flag}"),
        FactValue::Text { 0: text, .. } => format!("{word} {text:?}"),
        FactValue::Bytes { 0: bytes, .. } => format!("{word} {}", base64(bytes)),
        FactValue::Number { 0: number, .. } => format!("{word} {number}"),
        FactValue::Decimal { .. } => format!("{word} {}", base64(&value.encode())),
    }
}

/// A stated value as words.
fn stated_text(value: &RuleValue) -> String {
    match value {
        RuleValue::Fact { 0: held, .. } => value_text(held),
        RuleValue::Id { 0: unit, .. } => format!("id {unit}"),
        RuleValue::TimeSpan { 0: span, .. } => format!("{} span {} to {}", span_word(&SpanType::Time), span.start(), span.end()),
        RuleValue::AmountSpan { 0: span, .. } => format!("{} span {} to {}", span_word(&SpanType::Amount), span.start(), span.end()),
    }
}

/// Which members a filter takes, as words.
fn filter_text(filter: &Filter) -> String {
    let kind = match filter.kind() {
        Condition::Any => String::from("of any kind"),
        Condition::Only { 0: name, .. } => format!("of kind {name:?}"),
        Condition::OneOf { 0: names, .. } => format!("of one of the kinds {}", names_text(names)),
    };
    let state = match filter.state() {
        Condition::Any => String::from("in any state"),
        Condition::Only { 0: name, .. } => format!("in state {name:?}"),
        Condition::OneOf { 0: names, .. } => format!("in one of the states {}", names_text(names)),
    };
    format!("{kind} {state}")
}

/// Several names as words, in their order.
fn names_text(names: &[String]) -> String {
    names.iter().map(|name| format!("{name:?}")).collect::<Vec<String>>().join(", ")
}

/// An operand as words.
pub(super) fn operand_text(operand: &Operand) -> String {
    match operand {
        Operand::Fact { holder, attribute, fact_type } => format!("{} fact {attribute} of type {}", holder_word(holder), type_word(fact_type)),
        Operand::Identity(holder) => format!("id of the {}", holder_word(holder)),
        Operand::ActTime => String::from("the time of the act"),
        Operand::Constant(value) => format!("the value {}", stated_text(value)),
        Operand::Span { holder, start, end, span } => format!("{} span of the {} from fact {start} to fact {end}", span_word(span), holder_word(holder)),
        Operand::Count(filter) => format!("how many members {}", filter_text(filter)),
        Operand::Fold { function, attribute, fact_type, filter } => format!("the {} of fact {attribute} of type {} over the members {}", fold_word(function), type_word(fact_type), filter_text(filter)),
        Operand::Present { holder, attribute } => format!("whether the {} states fact {attribute}", holder_word(holder)),
        Operand::Check(rule) => format!("whether ({}) holds", rule_text(rule)),
        Operand::Stated(attribute) => format!("whether the act states fact {attribute}"),
        Operand::ActAgent => String::from("the agent of the act"),
        Operand::AgentOfEarlier { holder, attribute } => format!("the agent that last asserted fact {attribute} of the {}", holder_word(holder)),
        Operand::Holding { holder, measure } => format!("what the {} holds in measure {measure}", holder_word(holder)),
        Operand::Bounds { low, high } => format!("from {} to {}", stated_text(low), stated_text(high)),
    }
}

/// A rule as one line of words.
fn rule_text(rule: &Rule) -> String {
    format!("{} {} {}", operand_text(rule.left()), operator_word(&rule.operator()), operand_text(rule.right()))
}
