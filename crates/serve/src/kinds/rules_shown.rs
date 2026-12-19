//! A kind's rules as the route shows them.

use super::answers::RuleAnswer;
use super::operand_text::operand_text;
use super::words::operator_word;
use operators::rule::Rule;
use unit::rules::Rules;

impl RuleAnswer {
    /// The rule `rule`.
    pub(crate) fn of(rule: &Rule) -> Self {
        Self { left: operand_text(rule.left()), operator: String::from(operator_word(rule.operator())), right: operand_text(rule.right()), reads_time: rule.reads_time() }
    }
}

/// The rules of a kind, each as words, in the order declared.
pub(super) fn rules_of(rules: &Rules) -> Vec<RuleAnswer> {
    rules.each().map(RuleAnswer::of).collect()
}
