//! A kind's rules as the route shows them: as words and in the definitions file's own form.

use super::answers::RuleAnswer;
use super::naming::Naming;
use super::operand_text::operand_text;
use super::words::{fold_word, holder_word, operator_word, span_word, type_word};
use base::decimal::Decimal;
use base::fact::FactValue;
use base::id::Uuid;
use contract::names::name_of;
use contract::wire::base64;
use operators::rule::{Condition, Filter, Holder, Operand, Rule};
use operators::span::Ranged;
use operators::value::Value as RuleValue;
use serde_json::{Value, json};
use unit::rules::Rules;

impl RuleAnswer {
    /// The rule `rule`, with fact names from `naming` when the wall states them.
    pub(crate) fn of(rule: &Rule, naming: Option<&Naming<'_>>) -> Self {
        Self {
            left: operand_text(rule.left()),
            operator: String::from(operator_word(&rule.operator())),
            right: operand_text(rule.right()),
            reads_time: rule.reads_time(),
            form: rule_form(rule, naming),
        }
    }
}

/// The rules of a kind, each as words and in the file's form, in the order declared.
pub(super) fn rules_of(rules: &Rules, naming: &Naming<'_>) -> Vec<RuleAnswer> {
    rules.each().map(|rule| RuleAnswer::of(rule, Some(naming))).collect()
}

/// A fact's value as the definitions file writes it, or the engine's form for bytes.
fn value_form(value: &FactValue) -> Value {
    match value {
        FactValue::Time { 0: at, .. } => json!({"type": "time", "value": at}),
        FactValue::Amount { 0: minor, .. } => json!({"type": "amount", "value": minor}),
        FactValue::YesNo { 0: flag, .. } => json!({"type": "yes_no", "value": flag}),
        FactValue::Text { 0: text, .. } => json!({"type": "text", "value": text}),
        FactValue::Number { 0: number, .. } => json!({"type": "number", "value": number}),
        FactValue::Decimal { 0: decimal, .. } => json!({"type": "decimal", "value": decimal_text(decimal)}),
        FactValue::Bytes { 0: bytes, .. } => json!({"type": "bytes", "value": base64(bytes)}),
    }
}

/// A decimal as its text, such as `-0.0825` or `12.50`.
fn decimal_text(decimal: &Decimal) -> String {
    let units = decimal.units();
    let raw = units.unsigned_abs().to_string();
    let digits = match usize::try_from(decimal.scale().digits()) {
        Ok(digits) => digits,
        // `Scale` holds 0 to 18 only, so this arm is unreachable; the raw digits are still a value, never a panic.
        Err(_outside) => return raw,
    };
    let body = if digits == 0 {
        raw
    } else {
        let frac: String = raw.chars().rev().take(digits).collect::<Vec<_>>().into_iter().rev().collect();
        match raw.strip_suffix(&frac) {
            Some("") => format!("0.{raw:0>digits$}"),
            Some(whole) => format!("{whole}.{frac}"),
            None => raw,
        }
    };
    if units < 0 { format!("-{body}") } else { body }
}

/// A stated rule value in the definitions file's form, or the engine's form for ids and spans.
fn stated_form(value: &RuleValue) -> Value {
    match value {
        RuleValue::Fact { 0: held, .. } => value_form(held),
        RuleValue::Id { 0: unit, .. } => json!({"type": "id", "value": unit.to_string()}),
        RuleValue::TimeSpan { 0: span, .. } => json!({"type": "time_span", "start": span.start(), "end": span.end()}),
        RuleValue::AmountSpan { 0: span, .. } => json!({"type": "amount_span", "start": span.start(), "end": span.end()}),
    }
}

/// A condition on a member's kind or state as the definitions file writes it.
fn condition_form(condition: &Condition) -> Value {
    match condition {
        Condition::Any => json!("any"),
        Condition::Only { 0: name, .. } => json!({"only": name}),
        Condition::OneOf { 0: names, .. } => json!({"one_of": names}),
    }
}

/// Which members a filter takes, as the definitions file writes it.
fn filter_form(filter: &Filter) -> Value {
    json!({"kind": condition_form(filter.kind()), "state": condition_form(filter.state())})
}

/// The attribute as the definitions file names it: the stated name, or its id when the wall states none.
fn attribute_text(attribute: Uuid, naming: Option<&Naming<'_>>) -> String {
    match naming.and_then(|named| name_of(named.labels, attribute)) {
        Some(name) => String::from(name),
        None => attribute.to_string(),
    }
}

/// An operand in the definitions file's form; members and peers are marked by their holder, and a fold and an id keep the engine's form.
fn operand_form(operand: &Operand, naming: Option<&Naming<'_>>) -> Value {
    match operand {
        Operand::Fact { holder, attribute, .. } => match holder {
            Holder::Unit => json!({"fact": attribute_text(*attribute, naming)}),
            Holder::Node => json!({"node_fact": attribute_text(*attribute, naming)}),
            Holder::Member | Holder::Peer => json!({"fact": attribute_text(*attribute, naming), "holder": holder_word(holder)}),
        },
        Operand::Identity(holder) => match holder {
            Holder::Unit => json!("identity"),
            Holder::Member | Holder::Peer | Holder::Node => json!({"identity": holder_word(holder)}),
        },
        Operand::ActTime => json!("act_time"),
        Operand::ActAgent => json!("act_agent"),
        Operand::Constant(value) => json!({"value": stated_form(value)}),
        Operand::Span { holder, start, end, span } => match holder {
            Holder::Unit => json!({"span": {"start": attribute_text(*start, naming), "end": attribute_text(*end, naming), "type": span_word(span)}}),
            Holder::Member | Holder::Peer | Holder::Node => {
                json!({"span": {"holder": holder_word(holder), "start": attribute_text(*start, naming), "end": attribute_text(*end, naming), "type": span_word(span)}})
            }
        },
        Operand::Count(filter) => json!({"count": filter_form(filter)}),
        Operand::Fold { function, attribute, fact_type, filter } => json!({"fold": {"function": fold_word(function), "attribute": attribute_text(*attribute, naming), "type": type_word(fact_type), "filter": filter_form(filter)}}),
        Operand::Present { holder, attribute } => match holder {
            Holder::Unit => json!({"present": attribute_text(*attribute, naming)}),
            Holder::Member | Holder::Peer | Holder::Node => json!({"present": attribute_text(*attribute, naming), "holder": holder_word(holder)}),
        },
        Operand::Check(rule) => json!({"check": rule_form(rule, naming)}),
        Operand::Stated(attribute) => json!({"stated": attribute_text(*attribute, naming)}),
        Operand::AgentOfEarlier { holder, attribute } => match holder {
            Holder::Unit => json!({"agent_of_earlier": attribute_text(*attribute, naming)}),
            Holder::Member | Holder::Peer | Holder::Node => json!({"agent_of_earlier": attribute_text(*attribute, naming), "holder": holder_word(holder)}),
        },
        Operand::Holding { holder, measure } => match holder {
            Holder::Unit => json!({"holding": measure.to_string()}),
            Holder::Member | Holder::Peer | Holder::Node => json!({"holding": measure.to_string(), "holder": holder_word(holder)}),
        },
        Operand::Bounds { low, high } => json!({"bounds": {"low": stated_form(low), "high": stated_form(high)}}),
    }
}

/// A rule in the definitions file's form: its two sides and its operator.
fn rule_form(rule: &Rule, naming: Option<&Naming<'_>>) -> Value {
    json!({
        "left": operand_form(rule.left(), naming),
        "operator": operator_word(&rule.operator()),
        "right": operand_form(rule.right(), naming),
    })
}

#[cfg(test)]
mod tests {
    use crate::kinds::answers::RuleAnswer;
    use crate::kinds::naming::Naming;
    use base::fact::{FactType, FactValue};
    use base::id;
    use operators::rule::{Holder, Operand, Operator, Rule};
    use operators::value::Value as RuleValue;
    use serde_json::json;
    use std::collections::BTreeMap;
    use support::failure::Failure;

    #[test]
    fn correct_a_rule_reads_back_in_the_definitions_files_form_with_fact_names() -> Result<(), Failure> {
        let attribute = id::issue();
        let forbidden = match FactValue::text("forbidden") {
            Ok(value) => value,
            Err(refused) => return Err(Failure::missing("a text value", &refused)),
        };
        let rule = match Rule::declared(Operand::Fact { holder: Holder::Unit, attribute, fact_type: FactType::Text }, Operator::NotEqual, Operand::Constant(RuleValue::fact(forbidden))) {
            Ok(rule) => rule,
            Err(refused) => return Err(Failure::missing("a rule", &refused)),
        };
        let labels = BTreeMap::from([(attribute, String::from("status"))]);
        let declared = BTreeMap::new();
        let shown = RuleAnswer::of(&rule, Some(&Naming::of(&declared, &labels)));
        let form = json!({"left": {"fact": "status"}, "operator": "not_equal", "right": {"value": {"type": "text", "value": "forbidden"}}});
        if shown.form == form { Ok(()) } else { Err(Failure::unequal("the rule's file form", &form, &shown.form)) }
    }
}
