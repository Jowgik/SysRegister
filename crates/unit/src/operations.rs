//! The action operation kind (design.md 4.1: "An operation has typed parameters, a required grant, and an expansion into
//! operations of the level below"; design.md 4.2: "the wall writer expands the operation to its primitives from the declaration
//! version it holds, so the change set is the operation's own expansion"). An operation kind has typed parameters, the one grant it
//! needs and an expansion into bound steps. A step is a unit primitive and, for each part the primitive needs, the one place the
//! part comes from: a parameter of the operation (a fact's value, an amount), a unit an earlier step of the same expansion makes
//! (a member, the unit a path leaves or reaches), or the declaration itself (the kind a unit is made under, an attribute, a measure).
//! A call gives one argument of the right type for each parameter and no other, and is expanded to its parts from the arguments
//! and the steps alone: the same call is always the same expansion, and no caller states a part. A parameter no step reads, a step
//! that reads a parameter not declared, a step that names a unit no earlier step made, and an amount that is not an amount are no
//! kind. The grant the kind needs is one of the operations its expansion calls: grants at the level below are not implied
//! (design.md 4.5).
//!
//! A parameter is typed by a fact type or by a unit kind (`ParameterType`; founder, 2026-11-19, atoms-and-units: "yes. build it and run
//! the bars"): a unit parameter such as `buyer: customer` is handed by the caller as the id of an existing unit, held in the call and
//! never stored as a fact ("the identity is never a fact naming a unit"). A step takes a unit from such a parameter wherever it takes a
//! unit an earlier step made: a path's `from` or `to`, a node's member, and the unit of a State, Retract or Leave step. The unit is not
//! checked here: the writer checks that it exists in its wall, is of the kind declared and is acted for by the call's agent.
//!
//! It also names the attributes, each marked sensitive or not, the facts its actions may state, as an entity kind names the attributes
//! of its unit's facts (founder, 2026-11-17: "every unit must have a kind"): a fact outside them is refused `AttributeNotInKind`. A
//! kind that allows no fact names none; the maker has no default.

mod body;
pub mod bound;
mod bound_bytes;
mod calling;
mod declared;
mod guarded;
pub mod kind;
pub mod node_name;
pub mod parameter_type;
pub mod part;
pub mod place;
mod timed;

pub use bound::{Bound, StepCase};
pub use kind::Operation;
pub use node_name::NodeName;
pub use parameter_type::ParameterType;
pub use part::Part;
pub use place::Place;
