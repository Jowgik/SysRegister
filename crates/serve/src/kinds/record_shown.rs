//! The body of a kind of units that have a state, as the route shows it.

use super::answers::{RecordAnswer, TransitionAnswer, ValueAnswer};
use super::naming::Naming;
use super::rules_shown::rules_of;
use super::words::access_word;
use unit::access::Access;
use unit::records::Stateful;

/// The body of a kind of units that have a state, read through the facets' own accessors, with the value its kind declares when it does.
pub(super) fn record_of<B: Stateful>(kind: &B, access: &Access, value: Option<ValueAnswer>, naming: &Naming<'_>) -> RecordAnswer {
    RecordAnswer {
        access: String::from(access_word(access)),
        state: kind.state().to_string(),
        first: String::from(kind.first()),
        steps: kind.steps().map(|(from, to)| TransitionAnswer { from: String::from(from), to: String::from(to) }).collect(),
        rules: rules_of(kind.rules(), naming),
        value,
    }
}
