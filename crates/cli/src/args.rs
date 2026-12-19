//! The `jowgik` command's arguments, parsed once into a typed ask. Each verb is listed once (`verbs!`) with its words and each
//! field's type and flag. From that listing come `Ask`, the parse and the usage, so every value is read and typed in the parse and no command asks the arguments
//! again.

pub mod ask;
pub mod claimed;
pub mod flag;
mod flag_place;
mod given;
pub mod placement;
mod reading;
mod reading_claimed;
mod reading_needed;
mod reading_place;

pub use ask::Ask;
pub(crate) use ask::usage;
pub use claimed::Claimed;
pub use flag::Flag;
pub use placement::Placement;
