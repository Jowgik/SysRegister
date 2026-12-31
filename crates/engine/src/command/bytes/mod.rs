//! The stored form of a command (docs/design.md, section 9: "Every command is stored whole with the act it made"), behind one
//! pair of methods of the command: `Command::encode` gives its bytes and `Command::decode` gives the command back from them. Every
//! part of the command is written in a fixed order by the one codec of the engine's bytes (`base::codec`), each type by its own `Part`
//! in its own crate, each list with its count
//! and each case with its number, so the bytes name the command and no other, and `decode` reads exactly what `encode` wrote and
//! refuses what is left over or missing.
//!
//! This pair is the only place the form is known. The command's one fixed encoding under the origin's signature (founder-rulings.md
//! #trigger-and-action, decision 6b) is lane F1's; when it is committed, this pair gives and takes those bytes and nothing else
//! here changes.

mod act_facts;
mod asks;
pub mod begun;
pub mod called;
pub mod changed;
pub mod declare;
pub mod end;
mod envelope;
mod erasure;
mod fact_ask;
pub mod founds;
mod initiated;
mod into_acts;
pub mod keying;
mod kind_statement;
pub mod marks;
pub mod numbering;
pub mod realized;
mod sealed;
mod sent;
pub mod slot;
pub mod trigger;
mod whole;

pub use begun::{Begun, BegunCase};
pub use called::CalledCase;
pub use changed::ChangedCase;
pub use declare::DeclareCase;
pub use end::EndCase;
pub use founds::FoundsCase;
pub use keying::KeyingCase;
pub use marks::Marks;
pub use numbering::Numbering;
pub use realized::RealizedCase;
pub use slot::Slot;
pub use trigger::{OriginationCase, Trigger};
