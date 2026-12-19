//! Fact (founder-rulings.md#value; founder-rulings.md#atoms-and-units: "The properties are
//! id, value, fact, state, time, hash and seal"): an attribute and a value of one of six types, the property every atom that
//! holds facts takes. The value is one typed variant of `FactValue`, each variant holding a value already parsed: no raw text,
//! bytes or number enters a fact. A fact is never a relation to another unit: "relation facts. no such thing in a unit"
//! (founder-rulings.md#place); units connect through nodes. Which attributes a wall declares, and the check of a fact against
//! its declaration, are the engine's (design.md section 6, step 5: "Unit checks: type, limits, sides | Wall writer"); an
//! atom names no declaration.

pub mod fact_type;
pub mod facts;
pub mod held_fact;
mod leaf_fields;
mod limit;
pub mod need;
pub mod ordered;
mod row;
pub mod value;
mod value_bytes;

pub use fact_type::FactType;
pub use facts::Facts;
pub use held_fact::Fact;
pub(crate) use limit::VALUE_BYTES;
pub use need::Need;
pub use ordered::{Repeated, ordered};
pub use value::FactValue;
