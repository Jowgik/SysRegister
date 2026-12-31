//! The arguments of a run, parsed once into a typed ask. Each verb is listed once (`verbs!`) with its words and each field's type and
//! flag: a developer's in `developer`, an operator's in `ask`. From each listing come the enum, the parse and the usage, so every value
//! is read and typed in the parse and no command asks the arguments again.

pub mod ask;
pub mod chosen;
pub mod claimed;
pub mod developer;
pub mod flag;
mod flag_place;
mod given;
pub mod placement;
mod reading;
mod reading_chosen;
mod reading_claimed;
mod reading_needed;
mod reading_place;
mod verbs;

pub use ask::Ask;
pub use claimed::Claimed;
pub use developer::Developer;
pub use flag::Flag;
pub use placement::Placement;
pub(crate) use developer::OPERATOR;

/// The usage of every verb: a developer's, then an operator's under its word.
pub(crate) fn usage() -> String {
    let operators = Ask::usages().into_iter().map(|verb| format!("{OPERATOR} {verb}"));
    format!("sreg {}", Developer::usages().into_iter().chain(operators).collect::<Vec<_>>().join(" | "))
}
