//! Writes and reads by kind and fact names (ADR 0005 section 5; founder, 2026-11-27: "a developer coming from supabase will be fucked" with
//! ids on the wire). The front holds no developer's secret (design.md E1) and the claim of an act signs the hash of the act's exact body,
//! so a name cannot be turned into an id after the claim is made. Two routes serve a developer who writes names:
//!
//! - `POST /v1/walls/{wall}/acts/named` turns an act body written with names into the body the engine reads: each fact's `name` becomes
//!   its `attribute` (`Names::resolve` over the facts the wall declares, so an undeclared name is refused `FactNameUnknown`), and a start
//!   that names its kind only is given the version of the kind the wall holds in force. It answers the exact text and the hash the act's
//!   claim signs; the developer signs it and posts it to the one acts route. The front writes nothing here: the act is the developer's,
//!   proven and applied by the engine's writer as every act is.
//! - `POST /v1/walls/{wall}/units/{unit}/named` reads a unit by the fact names asked: the current value of each and every version that
//!   stated one.
//!
//! The units of a kind are listed by the existing `GET /v1/walls/{wall}/units?kind={name}`, which already takes the kind's name.

pub mod act;
mod act_bodies;
mod holdings_of;
mod linked_units;
mod named_act;
mod named_unit;
pub mod read;
mod translated;
pub mod translating;
mod unit_bodies;
mod unit_shaping;

pub use act::NamedAct;
pub use act_bodies::{NamedActAnswer, NamedActBody};
pub use read::NamedRead;
pub use translating::Translating;
pub use unit_bodies::{HoldingAnswer, LinkedUnitAnswer, NamedFactAnswer, NamedReadBody, NamedUnitAnswer, NamedVersionAnswer, NamedVersionFactAnswer};
