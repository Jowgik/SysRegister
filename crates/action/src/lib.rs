//! The action unit (founder-rulings.md#trigger-and-action: "trigger and action are two units"): the one step an act runs,
//! written once. An act has exactly one trigger, one action and one transaction (docs/design.md, section 4.2: "One
//! operation at any level is one act"); there is no second round, no round number and no leaf of a round before. An approval
//! is a fact of the act's node.
//! No wrapper types (founder, 2026-11-11: "WRAPPERS ARE BANNED"). No SQL and no database library.
//! The action unit's row: that the step ran, at a node, for a trigger. Which operation the act called and the level it entered by are the act node's (`node::Row`).
//! Its outcome is not here: what the act decided has one home, the transaction (SSOT). An action is finished when its
//! transaction is applied.
//!
//! An action is written once ("any change of that record is append only.", founder-rulings.md#what-jowgik-is), so it has
//! exactly one version: its state is that version, its facts and the node it meets at. Its hash is its leaf, over its
//! fields, its transaction and its facts in attribute order (Decided 2026-11-13b: "the previous hash, this transaction,
//! what changed"; "2 is ok."). Its transaction is taken from the transaction's own header by the act, never from a caller. Its
//! facts are those the engine checked against their declarations; each is a row of the action facts table. A stored action is a `Row`, the table's
//! row not yet held to its leaf and facts; `Row::assemble` is the one way from it to an `Action`.

pub mod act;
mod action_bytes;
pub mod action_leaf;
pub mod action_row;
mod action_rows;
pub mod action_unit;
mod assembled;
pub mod fact;
pub mod fields;
mod held;
pub mod made;
pub mod node;
pub mod operation;
pub mod refusal;
#[cfg(test)]
#[path = "../tests/doors/act.rs"]
mod doors;

pub use action_row::Row;
pub use action_unit::Action;
pub use fields::Fields;
