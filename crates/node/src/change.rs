//! A membership change (docs/design.md, section 3: "Membership: a row of its transaction: node, member, join or leave, a
//! sequence per (node, member), the node's count after it."; founder-rulings.md#transaction, "A sounds ok.": a membership,
//! the edge between a unit and a node, is its own change, never a fact and never a value). A change names the node, the member,
//! whether the member joins or leaves, the sequence of the change among the changes of that (node, member), the place of the
//! change among the changes of the node and the node's count after it. The transaction numbers it by its line, and no
//! caller gives any number: the roster does (`Roster::admit`).
//!
//! The store holds the shape and no text. The member's atom is the column its id is written in (one reference column for
//! each atom, a check that exactly one is set, a reference of each column to the table of its atom); join or leave is a
//! typed flag. Nothing of a member or a step is stored as text and read back by matching.
//!
//! Stopgap, one place: the leaf is in `Domain::Transaction` under the label `membership` (`LEAF_TAG`), because the change is a
//! part of a transaction and the unit crate has no domain for it. The label is part of what is hashed, never stored.

mod assembled;
mod change_leaf;
pub mod changes;
mod changes_leaf;
mod checked;
pub mod draft;
pub mod membership;
pub mod numbered;
mod parsed;
pub mod step;

pub use changes::Changes;
pub use draft::Draft;
pub use membership::Change;
pub use numbered::Numbered;
pub use step::Step;
