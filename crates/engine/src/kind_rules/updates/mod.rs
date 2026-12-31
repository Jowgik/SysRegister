//! The updates of a wall's kinds (design.md 4.7: "Every update, a declared version, a move, a data step, a deprecation, a retirement and a
//! rollback alike, carries its tag from one closed set and a stated reason, both recorded with its act and shown with it").
//!
//! The tag is read from the facts the act's action states and from whether the act carries a data step, all sealed with the act, by the one
//! reading of this module: which act carries the version and the version it restores (`kind_rules::carried`), or which step of a kind's end it
//! takes (`kind_rules::ending`). No second fact holds the tag, so a record never states one that contradicts its act, and an act written
//! before the tags were reads with its own. The reason is the one the act is signed with (`transaction::stated_reason`).
//!
//! A retirement has no act of its own: a kind retires at the end the last step recorded, so its tag is read from where the kind stands
//! (`Update::retired`) and its reason is that step's.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod reading;
pub mod reason;
pub mod tag;
pub mod update;

pub use reason::UpdateReason;
pub use tag::{Stepped, UpdateTag};
pub use update::{Changes, Update, Updated};
