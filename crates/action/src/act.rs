//! An act (founder-rulings.md#trigger-and-action; docs/design.md, section 4.2: "One operation at any level is one act"): it
//! begins its own node, which holds its trigger, its action and its transaction. An act has exactly one trigger, one action
//! and one transaction; the type holds no second round, so an act with two cannot be built. The act's step is one
//! message-passing step: value moves and membership changes are its messages, the readout is the paths' per-measure
//! balance, and a refused act moves nothing.
//!
//! Option D (founder-rulings.md#atoms-and-units, "skip drill. accept d for now."): an act takes its trigger and its
//! transaction as the units themselves, never their bare ids, and issues its node's and its action's ids here from the
//! trigger; its time is its transaction's. A unit of another atom where one is wanted does not compile
//! (tests/compile-proof/programs/atoms/act-*.rs).

pub mod act_unit;
pub mod action_id;
pub mod begin;
pub mod entry;

pub use act_unit::Act;
pub use entry::Entry;
