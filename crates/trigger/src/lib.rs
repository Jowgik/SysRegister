//! The trigger unit (founder-rulings.md#trigger-and-action, "a trigger is an action done based on some work"; #trigger-and-action, "a trigger has
//! stops after it initiate the change"; #atoms-and-units, "trigger and action are two units"). A trigger is what starts an action:
//! a wall, its id, its origin, the agent and action it names, the hash of what it asks, an optional custom key, and the
//! proof of its origin, and its facts, each checked against its declaration (`fact`). It stands on the crates its manifest names, and holds only its own layers. No SQL and no database library: only the
//! engine executes (founder-rulings.md#no-sql-and-strict-code).
//! The trigger unit's one row (founder-rulings.md#trigger-and-action, #atoms-and-units; #transaction, rule 1): a proven claim with its
//! proof, its time, the transaction that wrote it and its leaf. Proving a `Received` at a time gives a `Proven` claim,
//! which has no leaf and no row; the act makes the `Trigger` from it and its transaction (`Act::begin`,
//! Decided 2026-11-13b, docs/founder-rulings.md#the-test), as it makes its action from that transaction, so the
//! trigger's leaf holds "the previous hash, this transaction, what changed" (Decided 2026-11-13b). A stored row becomes a
//! trigger only by `Row::checked`, which holds it to its leaf. Its time is the system's, the writer's time at which the proof was
//! checked, never the origin's (founder-rulings.md#time, "any unit requiring hash must have time"), so the claim, which the origin signs, holds none. Its table has a key on the wall and id, one custom
//! key per origin, and a check on the custom key's length; every statement is built by sea-query from typed expressions.
//!
//! A trigger stops once it starts the change ("a trigger has stops after it initiate the change.",
//! founder-rulings.md#trigger-and-action) and is written once ("any change of that record is append only.",
//! founder-rulings.md#what-jowgik-is), so it has exactly one version: its state is that version, its facts and the node it
//! meets at, and its rolling hash has no previous link, as a record's first version. Its hash is its leaf. Its facts are
//! those the engine checked against their declarations, each attribute once, and each is a row of the trigger facts table.

mod checked;
pub mod claim;
pub mod fact;
pub mod key;
pub mod proven;
pub mod refusal;
pub mod source;
pub mod trigger_leaf;
pub mod trigger_row;
mod trigger_rows;
pub mod trigger_unit;
pub mod written;

pub use proven::Proven;
pub use trigger_row::Row;
pub use trigger_unit::Trigger;
