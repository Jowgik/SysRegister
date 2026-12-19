//! What a statement does to a unit (founder-rulings.md#transaction, rule 1): it changes the
//! unit or it changes nothing. A holding changes only by the paths of a transaction (a path whose nets are zero changes
//! nothing, `crate::path::Nets`); a fact changes the unit's facts
//! unless it states what the unit already states (an assertion of the value it holds) or takes back what it does not hold
//! (a retraction of a fact never asserted or already taken back, or of a value other than the one it holds: a retraction names
//! the value it takes back). The functions are pure over what the engine read of the
//! unit's last statement of the attribute; whether a whole transaction changes anything is the transaction unit's check.

pub mod changed;
pub mod held;
pub mod of_fact;
pub mod round;

pub use changed::Effect;
pub use held::Held;
