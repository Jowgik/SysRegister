//! The command as the store holds it (docs/design.md, section 9: "Every command is stored whole with the act it made"): one row
//! for each act, written in the act's own database transaction, with the transaction the act made, the bytes of the command
//! (`Command::encode`) and, like every row, its tag (design.md E4). A row is written once and never changed. A wall's founding
//! act is stored the same way. A command that made no act (its trigger was not proven, or its key repeats an ask already
//! recorded) is no row: there is no act for it to belong to, and it changed nothing.

pub mod command_row;
pub mod names;

pub use command_row::CommandRow;
pub use names::{CommandColumn, CommandConstraint};
