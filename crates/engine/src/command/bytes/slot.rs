//! Where a value of a command stands.

use crate::command::changing::Changed;
use base::id::Uuid;

/// Where a value of a command stands, which says whether it is personal data and which key seals it: a fact the act states of a
/// unit or a structural node, a fact of the act's own parts, or a call's argument by its parameter's name.
#[derive(Debug, Clone)]
pub enum Slot<'a> {
    /// A fact of this attribute the act states of this unit or node: personal when a kind marks the attribute sensitive, and then
    /// sealed under that fact's own key (`Changed::value_id`), the key its fact row is sealed under, so one erasure closes both.
    Stated(Changed, Uuid),
    /// A fact of this attribute of the act's own trigger, action, transaction or node, which no fact row holds sealed: personal when
    /// a kind marks the attribute sensitive.
    Act(Uuid),
    /// The argument of the parameter of this name: personal when the held kind binds it to a sensitive attribute.
    Argument(&'a str),
}
