//! The answers of the two routes that show what the sealer signed (ADR 0005 section 5, bar 12): a wall's signed head at a number, and a
//! kind's declaring act as its wall sealed it, each declared once in the contract's own macro (`wire_types!`) and built from the
//! engine's own readers (`Walls::signed_head`, `Walls::declaring`), borrowing what they give and copying no value beside it.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod block_reading;
mod block_shaping;
pub mod declaring;
mod declaring_shaping;
pub mod head;
mod head_reading;
mod head_shaping;

pub use declaring::{ActionAnswer, ActionFactAnswer, BlockAnswer, DeclaringAnswer, EntryAnswer, ProofAnswer};
pub use head::HeadAnswer;
