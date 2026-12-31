//! The links an entity kind declares (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it", to "may the link be
//! declared on the kind in the definitions file (a field naming its target kind and node kind), with the engine expanding a start
//! of that kind into start plus joins in one act, and `get` returning the linked units by name?"). A link is a named field of the
//! kind: the kind its target unit must be, the kind of node that joins the two, and whether a start must name a target. A unit
//! carries no relation fact (founder-rulings.md#place, 2026-11-11, "relation facts. no such thing in a unit. kinds connect by
//! nodes"): the field is the kind's declaration of what a start of it joins, never a value a unit holds.
//!
//! The links are the last part of an entity's body and are written only when the kind declares one, so a kind that declares none
//! writes the bytes it always wrote and a body written before links reads back with none (expand, migrate, contract: the same
//! trailer rule as a membership's member kinds). A trailer that states no link is no body: one set of links has one set of bytes.

pub mod begins;
mod bytes;
mod declaring;
pub mod held;
pub mod link;
mod shift;

pub use begins::Begins;
pub use held::Links;
pub use link::Link;
