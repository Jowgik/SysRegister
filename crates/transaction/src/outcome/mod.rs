//! What a transaction came to (rule 1; founder-rulings.md#transaction, "yes. the system must show"): it was applied, or it was
//! refused with the typed code of the refusal, and a refusal moves nothing. A cause names the refusal of the unit it came
//! from; the enum of causes is the engine's, and the atom takes it as a type parameter (`Cause`).

pub mod came_to;
pub mod cause;
mod outcome_fields;
pub mod stored;
pub mod tag;

pub use came_to::Outcome;
pub use cause::Cause;
pub use tag::Tag;
