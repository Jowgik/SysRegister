//! What an act does besides moving value.

use crate::command::{Changed, Content};
use crate::keyed::Keyed;
use crate::plan::bounded::Bounded;
use record::effect::Effect;

impl Bounded<'_> {
    /// What the act does besides moving value, asked of the command itself (rule 1): the declarations and keys from their owners
    /// (`Content::declared_effect`, `Keyed::changes`), then a start, a membership, a node it changes, a kind it carries, a unit whose
    /// facts it states. Whether a unit's facts leave it as it was is held by `Plan::restated`; the paths' own effect joins in
    /// `Counted::changes`.
    pub(super) fn effect_of(content: &Content) -> Effect {
        let unit_facts = content.changes().iter().any(|change| match change.changed() {
            Changed::Unit(_unit) => !change.facts().is_empty(),
            Changed::Node(_node) => false,
        });
        let node_changes = content.changes().iter().any(|change| match change.changed() {
            Changed::Unit(_unit) => false,
            Changed::Node(_node) => true,
        });
        let changes = [
            !content.starts().is_empty(),
            !content.links().is_empty(),
            node_changes,
            content.carries_kind(),
            unit_facts,
            // An erasure ends values: their keys are destroyed once the act is in the record (ADR 0012 step 2).
            !content.erasures().is_empty(),
        ];
        let rest = if changes.into_iter().any(|changed| changed) { Effect::Changes } else { Effect::Nothing };
        rest.with(content.declared_effect()).with(Keyed::changes(content))
    }
}
