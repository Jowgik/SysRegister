//! A page of the units of one kind, held to tests of their current facts, put in the order of one fact and cut from a cursor
//! (ADR 0004; founder-rulings.md#cell-and-scale, 2026-12-01: "yes. put an agent on it. don't create chokepoints"). A page is a
//! few steps, each one statement the database answers from its indexes, so a page reads its own rows and a kind of many units
//! costs no more than a kind of few:
//!
//! - the held step: the units that hold the ordered fact now, in the order of its value and then of their id, from the cursor on;
//! - the lacking step: the units that hold no such fact now, in the order of their id, from the cursor on;
//! - the plain step: with no order, the units in the order of their id, from the cursor on.
//!
//! A fact is current as `Lined::current` says (the one home of that rule), asserted, and a test holds it by the keys of
//! `keyed::key`. A page's rows are the units' own rows (`Start`), so the engine reads each as it reads any, its tag checked. The
//! statements are built here; the engine runs them and reads the rows (`docs/design.md`, section 7, E6).

pub mod after;
pub mod asked;
pub mod cut;
pub mod direction;
pub mod filter;
mod holding;
mod inside;
pub mod ordered;
pub mod place;
pub mod reach;
pub mod scalar;
mod scalar_keyed;
pub mod segment;
mod selecting;
mod selecting_held;
pub mod sort;
pub mod step;
mod stepping;
pub mod unkeyed;
pub mod value_test;

pub use after::After;
pub use asked::Page;
pub use cut::Cut;
pub use direction::Direction;
pub use filter::Filter;
pub use ordered::Ordered;
pub use place::Place;
pub use reach::Reach;
pub use scalar::Scalar;
pub use segment::Segment;
pub use sort::Sort;
pub use step::Step;
pub use unkeyed::Unkeyed;
pub use value_test::Test;
