//! The transaction unit (founder-rulings.md#atoms-and-units, "keep transaction unit"; #transaction and #value, rules 1, 2
//! and 5): what happened, written once and never changed. One trigger, one reason, one agent, one time, an outcome and the
//! paths of what moved. It stands on the crates its manifest names, and holds only its own layers. No SQL and no database library:
//! only the engine executes (founder-rulings.md#no-sql-and-strict-code).
//! The transaction (founder-rulings.md#atoms-and-units; #transaction, rule 1; #value, rule 5): what happened, written once. It
//! names its trigger and takes its wall from it. Its agent and action are the trigger's and are read through the trigger
//! it names, never copied into its row (founder-rulings.md#state: "4. confirm it. ssot is a must", "9. leave and clean"),
//! so no caller can state a different agent than the trigger proved. Its time is the writer's. Its leaf is one formula,
//! `base::leaf`, over every field in a fixed order and then every path, so a changed field, a changed path or a changed
//! order of paths changes it. The header is the row of the transactions table and each path a row of the paths table.
//!
//! A transaction is written once ("any change of that record is append only.", founder-rulings.md#what-jowgik-is), so it has
//! exactly one version: its state is that version, its paths, its facts and its trigger's node, and its rolling hash has no
//! previous link, as a record's first version. Its hash is its leaf. Its facts are those the engine checked, a refused
//! transaction's too: they describe it and change no other unit's fact. Each fact is a row of the transaction facts table.

mod assembled;
pub mod body;
mod body_fields;
pub mod ceiling;
pub mod changes;
pub mod connected;
pub mod fact;
pub mod header;
mod held;
pub mod made;
pub mod outcome;
pub mod path;
pub mod paths;
pub mod reason;
pub mod refusal;
pub mod required;
pub mod transaction_leaf;
mod transaction_rows;
pub mod transaction_unit;
pub mod trigged;
#[cfg(test)]
#[path = "../tests/doors/path.rs"]
mod doors;

pub use body::Body;
pub use header::Header;
pub use paths::Paths;
pub use reason::stated_reason;
pub use required::Required;
pub use transaction_unit::Transaction;
pub use trigged::Trigged;
