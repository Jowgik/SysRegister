//! Is one rule of a kind as the file writes it.

use crate::definitions::rule_def::filter_file::FilterFile;
use crate::definitions::rule_def::fold_file::FoldFile;
use crate::definitions::rule_def::operator_word::OperatorWord;
use crate::definitions::rule_def::value_file::ValueFile;
use serde::Deserialize;

/// One rule of a kind as the file writes it: its left operand, its operator and its right operand.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    pub(super) left: OperandFile,
    pub(super) operator: OperatorWord,
    pub(super) right: OperandFile,
}

/// One side of a rule as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum OperandFile {
    /// A fact of the unit, by its name.
    Fact(String),
    /// Whether the unit holds the fact of this name: yes or no.
    Present(String),
    /// Whether the act states the fact of this name: yes or no.
    Stated(String),
    /// The agent of the act that last asserted the fact of this name before this act.
    AgentOfEarlier(String),
    /// A span of two facts of the unit, a time span or an amount span by their type.
    Span {
        /// The fact that starts the span.
        start: String,
        /// The fact that ends it.
        end: String,
    },
    /// What the unit holds in the measure of this name, as the act leaves it.
    Holding(String),
    /// The unit's id.
    Identity,
    /// The time of the act.
    ActTime,
    /// The agent of the act.
    ActAgent,
    /// A stated value.
    Value(ValueFile),
    /// The two stated bounds of a `between`, both included.
    Bounds {
        /// The lowest value within.
        low: ValueFile,
        /// The highest value within.
        high: ValueFile,
    },
    /// Whether another rule holds: yes or no.
    Check(Box<RuleFile>),
    /// A fact of the node, by its name: a membership kind's rule alone (ADR 0020).
    NodeFact(String),
    /// How many members of the node the filter takes: a membership kind's rule alone (ADR 0020).
    Count(FilterFile),
    /// The sum, lowest, highest or distinct count of one fact over the members the filter takes: a membership kind's rule alone.
    Fold(FoldFile),
}
