//! The one word of each case of an engine enum.

use base::fact::FactType;
use engine::declaration::fact::Class as FormatClass;
use engine::kind_rules::carried::Act;
use operators::rule::{Fold, Holder, Operator, SpanType};
use record::value::Permit;
use unit::access::Access;
use unit::shelf::Class;
use unit::transactions::Effect;
use unit::unique::Comparison;

/// The class's name on the wire, each written once.
pub(super) const fn class_word(class: &Class) -> &'static str {
    match class {
        Class::Entity => "entity",
        Class::Membership => "membership",
        Class::Operation => "operation",
        Class::Transaction => "transaction",
        Class::Agent => "agent",
        Class::Trigger => "trigger",
    }
}

pub(super) const fn act_word(act: &Act) -> &'static str {
    match act {
        Act::Declared => "declared",
        Act::Moved => "moved",
    }
}

pub(super) const fn access_word(access: &Access) -> &'static str {
    match access {
        Access::Open => "open",
        Access::Closed => "closed",
    }
}

pub(super) const fn type_word(fact_type: &FactType) -> &'static str {
    match fact_type {
        FactType::Time => "time",
        FactType::Amount => "amount",
        FactType::YesNo => "yes_no",
        FactType::Text => "text",
        FactType::Bytes => "bytes",
        FactType::Number => "number",
        FactType::Decimal => "decimal",
    }
}

pub(super) const fn holder_word(holder: &Holder) -> &'static str {
    match holder {
        Holder::Unit => "unit",
        Holder::Member => "member",
        Holder::Node => "node",
        Holder::Peer => "peer",
    }
}

pub(super) const fn operator_word(operator: &Operator) -> &'static str {
    match operator {
        Operator::Equal => "equal",
        Operator::NotEqual => "not_equal",
        Operator::LessThan => "less_than",
        Operator::LessThanOrEqual => "less_than_or_equal",
        Operator::GreaterThan => "greater_than",
        Operator::GreaterThanOrEqual => "greater_than_or_equal",
        Operator::Between => "between",
        Operator::Overlaps => "overlaps",
        Operator::Disjoint => "disjoint",
        Operator::Contains => "contains",
        Operator::Adjacent => "adjacent",
        Operator::Implies => "implies",
    }
}

pub(super) const fn fold_word(fold: &Fold) -> &'static str {
    match fold {
        Fold::Sum => "sum",
        Fold::Minimum => "minimum",
        Fold::Maximum => "maximum",
        Fold::Distinct => "distinct count",
    }
}

pub(super) const fn span_word(span: &SpanType) -> &'static str {
    match span {
        SpanType::Time => "time",
        SpanType::Amount => "amount",
    }
}

pub(super) const fn effect_word(effect: &Effect) -> &'static str {
    match effect {
        Effect::Value => "value",
        Effect::Fact => "fact",
        Effect::Membership => "membership",
    }
}

pub(super) const fn class_name(class: &FormatClass) -> &'static str {
    match class {
        FormatClass::Digit => "digit",
        FormatClass::Letter => "letter",
        FormatClass::Space => "space",
        FormatClass::Punctuation => "punctuation",
        FormatClass::LineBreak => "line_break",
        FormatClass::Tab => "tab",
        FormatClass::Symbol => "symbol",
        FormatClass::Mark => "mark",
        FormatClass::UnicodePunctuation => "unicode_punctuation",
    }
}

pub(super) const fn permit_word(permit: &Permit) -> &'static str {
    match permit {
        Permit::Allowed => "allowed",
        Permit::Refused => "refused",
    }
}

pub(super) const fn comparison_word(comparison: &Comparison) -> &'static str {
    match comparison {
        Comparison::Exact => "exact",
        Comparison::IgnoringCase(_) => "ignoring_case",
    }
}
