//! The record of commands (docs/design.md, section 9): every command is stored whole with the act it made (`row`, and `command::bytes` for its form);
//! recovery applies the stored changes and reproduces every hash (`Record::recover`); the determinism check runs every stored
//! command again, in sequence, at its recorded time, and compares what it makes with what is stored (`Record::check`). A
//! difference is a `Finding` with its act and nothing is written or overwritten by either: both only read.
//!
//! The sequence of a wall is the number of its blocks (design.md section 11): each act has one block, so the acts are read in the
//! order of their blocks. The acts of one batch are sealed under the batch's one root (design.md section 8), so a batch is read
//! back as a run of consecutive acts whose blocks hold the same root; recovery applies a run's changes as one update of the tree
//! and a re-run gives a run's commands to the writer together. The versions an act was judged under are the declarations in
//! force at its place in that sequence: the declarations are acts of the same sequence, so a re-run in order meets each under
//! the same ones.

pub mod act;
pub mod carriage;
mod carrying;
pub mod difference;
pub mod entry;
pub mod fault;
pub mod finding;
mod loading;
pub mod reading;
mod recorded_outcome;
pub mod recovery;
pub mod replay;
pub mod row;
pub mod unkept;
pub mod whole;

pub use act::Act;
pub use carriage::Carriage;
pub use difference::Difference;
pub use entry::{Entry, Kept};
pub use finding::Finding;
pub use reading::Reading;
pub use recovery::Recovery;
pub use unkept::Unkept;
pub use whole::Record;
