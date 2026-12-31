//! A request's membership changes (founder-rulings.md#transaction, answer 1: "approved the recommendations."; rule 1; design.md
//! section 3): a typed part of the
//! transaction, beside its paths and fact changes. A change names a unit the caller holds (`Held`) and a node it holds
//! (`Meeting`), never a bare id, and holds no role. A request may also begin a node of its own (`Beginning`), by its first
//! member.
//!
//! The part is asked here and decided here: the engine reads what stands (`Found`: the nodes and members that exist, the
//! acts' nodes, the current roster) and `Asked::admit` returns the `Linked` part the act takes, or the one refusal. An act
//! takes no membership in any other way: `Linked` is made only by `admit`, and `Changes::parse` is private to this crate.

pub mod admit;
pub mod asked;
mod asked_fields;
pub mod beginning;
mod beginning_bytes;
pub mod found;
pub mod held;
pub mod linked;
pub mod meeting;
pub mod named;
pub mod parts;
mod units;

pub use asked::Asked;
pub use beginning::Beginning;
pub use found::Found;
pub use held::Held;
pub use linked::Linked;
pub use meeting::Meeting;
pub use named::Named;
pub use parts::Parts;
