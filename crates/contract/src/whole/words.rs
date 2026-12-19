//! The one word of an act's operation and of the level it entered by.

use action::operation::{Level, Operation};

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

/// The name of the level an act entered by, on the wire.
#[must_use]
pub const fn level_word(level: &Level) -> &'static str {
    match level {
        Level::Unit => "unit",
    }
}
