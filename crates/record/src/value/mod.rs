//! Value (founder-rulings.md#value, rules 2, 4, 5): only what must balance, per record unit and per
//! measure. An amount is whole minor units with checked arithmetic only. A holding is one record unit's balance in one
//! measure. A holding goes below zero only where the unit may owe and above zero only where it may hold, both
//! declared once at the unit's start (rule 4). Value lives on record units only; a node holds none
//! (founder-rulings.md#atoms-and-units). Amounts in two measures never combine (rule 5).
//!
//! A holding changes by the paths of a transaction and by nothing else (design.md, section 5): `Holdings::of` derives every
//! row from the nets of the paths (`crate::path::Nets`), the one source. The rules here are pure functions over
//! typed state the engine reads and hands in; the sum of a transaction's paths per measure is the transaction unit's check,
//! since a path is that unit's.

pub mod holding;
pub mod holding_row;
pub mod holdings;
pub mod permit;
pub mod sides;
mod sides_bytes;
pub mod sign;
#[cfg(test)]
#[path = "../../tests/doors/value.rs"]
mod doors;

pub use holding::Holding;
pub use holding_row::HoldingRow;
pub use holdings::Holdings;
pub use permit::Permit;
pub use sides::Sides;
pub use sign::Sign;
