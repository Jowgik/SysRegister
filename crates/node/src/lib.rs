//! The node unit (founder-rulings.md#atoms-and-units: "node as fifth unit"): a junction where units meet, many to many.
//! It carries an id and its state: versions, each with a time, a rolling leaf and its facts. It names no user unit; it
//! holds no value and no relation fact. A membership change is a row of the transaction that made it
//! (founder-rulings.md#transaction, answer 1), never a row of the node.
//! No wrapper types (founder, 2026-11-11: "WRAPPERS ARE BANNED"): an id is a `base::id::Uuid` held as a field.
//! No SQL and no database library.
//! The node (founder-rulings.md#atoms-and-units: "node as fifth unit"; "a realized atom is an unit"): a unit with an id,
//! its state, its facts and the rolling hash of each version of its state. It names no unit of a user
//! (founder-rulings.md#fact-and-unit: "no kinds in the core units."). It holds no value ("1. no."), no relation fact and no
//! membership row: a membership change is a row of the transaction that made it (founder-rulings.md#transaction, answer 1).
//!
//! State is held as the record holds it (founder-rulings.md#state, "T is ok."): a time-ordered chain of versions, each
//! written once by the transaction that made it, with one current row beside it that names the last. Each version carries a
//! rolling hash (founder-rulings.md#hash-and-seal, "2 is ok."): its leaf is one formula over the previous version's leaf (an
//! explicit absence for version 1), the node, the version, the transaction, the time and every fact the version states.
//! A node's state is its facts and the nodes it meets at (founder-rulings.md#atoms-and-units, "1. no.": no value). Each version holds
//! the facts it asserts or takes back, append-only (founder-rulings.md#what-jowgik-is: "any change of that record is
//! append only."). The nodes it meets at are memberships, rows of the transactions that made them
//! (founder-rulings.md#transaction, answer 1): they are read from those rows and never copied into a version (SSOT).
//!
//! Five tables, each with a fn the engine's schema steps take: `Header::table` (nodes), `VersionRow::table` (node
//! versions), `FactRow::table` (node facts), `Current::table` (node current).
//!
//! A version's leaf is in `Domain::Node` (`base::leaf`). A leaf already written sits in `Domain::Record` under the text
//! tag `node`, the stopgap `Domain::Node` replaces (docs/defects.md row 70): `State::assemble` reads that form beside
//! the node domain while those leaves migrate; the release's contract step removes it once none remains.

mod assembled;
pub mod begun;
pub mod change;
pub mod current;
pub mod fact;
pub mod fact_row;
pub mod following;
pub mod graph;
pub mod header;
pub mod last;
pub mod link;
pub mod member;
mod next_version;
pub mod node_unit;
pub mod refusal;
pub mod roster;
pub mod state;
mod state_rows;
pub mod version_leaf;
pub mod version_row;
#[cfg(test)]
#[path = "../tests/doors/begun.rs"]
mod doors;
#[cfg(test)]
#[path = "../tests/doors/loops.rs"]
mod loop_doors;

pub use current::Current;
pub use fact_row::FactRow;
pub use header::Header;
pub use last::Last;
pub use node_unit::Node;
pub use state::State;
pub use version_leaf::LeafTag;
pub use version_row::VersionRow;
