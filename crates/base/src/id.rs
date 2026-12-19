//! Id (founder, "identity! right.", a ruling no doc holds; founder-rulings.md#atoms-and-units, 2026-11-12,
//! "agreed with the recommendation."): a uuid version 7, issued by the engine. An id is one plain value, so it is defined
//! once as its check and held as a plain private field of the unit it names, never in a single-field type (ban 17). No
//! function takes a value to make an id: `issue` makes a new one, `parse` and `from_bytes` read one that was issued and
//! refuse all but version 7 of RFC 9562.

pub mod checked;
mod derived;
mod held_time;
pub mod issued;

pub use checked::{from_bytes, parse};
pub use derived::{derive, derived};
pub use held_time::micros;
pub use issued::issue;
pub use uuid::Uuid;
