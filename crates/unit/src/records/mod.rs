//! The entity kind (founder, 2026-11-17: "remember, kinds are generic properties of the units, blocks and modules. they
//! accumulate properties from below too."; "one record makes more sense"; "entity is fine"). An `Entity` is a unit with facts and
//! a state, and its measures with the two sides it declares are a property it may or may not declare. An entity that declares
//! no measures is one whose every value move is refused (`ValueNotDeclared`), and an entity that declares an empty list says
//! so: no default stands for the measures. No product word is here: what a fact or a state means is a wall's.
//!
//! A kind refers to a fact by its attribute and to a measure by its id; the type and the limits of a fact are the wall's
//! declaration of the attribute, held once there (SSOT), and the writer holds every fact to it.
//!
//! What a record-like kind (Entity, Agent) declares about its unit, its facts with their marks, its state attribute, its first
//! state, its steps and its rules, has one owner, `Facets`, held by both kinds and reached through one sealed trait,
//! `Stateful`: the state machine is written once, here, and neither kind holds a copy of it.

pub mod business_date;
pub mod describes;
pub mod entity;
mod entity_body;
mod entity_declaring;
pub mod facets;
mod facets_bytes;
mod facets_declaring;
mod facets_judging;
mod facets_shift;
pub mod generic;
pub mod leg;
pub(crate) mod sealed;
pub mod sensitivity;
pub mod stateful;
pub mod valued;

pub use business_date::BusinessDate;
pub use describes::Describes;
pub use entity::Entity;
pub use facets::Facets;
pub use generic::Generic;
pub use leg::Leg;
pub use sensitivity::Sensitivity;
pub use stateful::Stateful;
pub use valued::{Valued, ValuedCase};
