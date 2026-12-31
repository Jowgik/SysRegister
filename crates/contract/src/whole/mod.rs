//! The parts of an act's outcome read whole (defects.md row 139): the block that seals it, the versions it made with their proofs, the
//! facts it stated, the members it joined, the value it moved and what it called, each built from the engine's own read of the act
//! (`Walls::act_whole`, `Walls::calls_of`).
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod answers;
pub mod shaping;
pub mod words;

pub use answers::{ActFactAnswer, ArgumentAnswer, CallAnswer, ChangedAnswer, HandedAnswer, JoinedAnswer, MovedAnswer};
pub use shaping::sealing_block;
pub use words::{clause_word, level_word, operation_word, sole_operation};
