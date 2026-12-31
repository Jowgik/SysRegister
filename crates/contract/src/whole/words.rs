//! The one word of an act's operation, of a clause of a grant's scope and of the level an act entered by.

use action::operation::{Level, Operation};
use engine::grant::ClauseCase;

/// The name of a clause of a grant's scope on the wire, each written once: the grants route shows a clause by it, and the SDKs state a
/// clause by it (`crate::sdk_scope`).
#[must_use]
pub const fn clause_word(clause: &ClauseCase) -> &'static str {
    match clause {
        ClauseCase::Kind => "kind",
        ClauseCase::Fields => "fields",
        ClauseCase::Holds => "holds",
        ClauseCase::Moves => "moves",
    }
}

/// The name of an operation on the wire, each written once.
#[must_use]
pub const fn operation_word(operation: &Operation) -> &'static str {
    match operation {
        Operation::Start => "start",
        Operation::State => "state",
        Operation::Retract => "retract",
        Operation::Join => "join",
        Operation::Leave => "leave",
        Operation::Move => "move",
        Operation::Declare => "declare",
        Operation::End => "end",
        Operation::Found => "found",
        Operation::BeginKey => "begin_key",
        Operation::EndKey => "end_key",
        Operation::Grant => "grant",
        Operation::Read => "read",
        Operation::Erase => "erase",
    }
}

/// The one operation of an act whose content was one, of the names of every operation it called; none when it called none or several.
#[must_use]
pub fn sole_operation(operations: &[String]) -> Option<String> {
    match operations {
        [only] => Some(only.clone()),
        [] | [_, _, ..] => None,
    }
}

/// The name of the level an act entered by, on the wire.
#[must_use]
pub const fn level_word(level: &Level) -> &'static str {
    match level {
        Level::Unit => "unit",
    }
}
