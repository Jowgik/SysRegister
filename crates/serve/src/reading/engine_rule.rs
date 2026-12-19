//! A refusal of a kind as the front shows it.

use contract::refusal::Refusal;
use engine::kind_rules::refusal::Rule;
use engine::refusal::Refusal as EngineRefusal;

/// A refusal of a kind as the engine gives it, shown whole.
pub(crate) fn engine_rule(rule: Rule) -> Refusal {
    Refusal::from(EngineRefusal::from(rule))
}
