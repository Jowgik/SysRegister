//! The engine operation identity and its one state model, as the contract offers them to the front and the SDKs.
//!
//! The types live once in the engine (`engine::operation`, `trigger::claim::OperationKey`) and are offered here without a copy: the
//! operation identity is the origin and the caller's key text, independent of the trigger id and of any framework call id, and the
//! record's states are `claimed`, `applied`, `unknown`, `reconciled` and `declined` with their one expiry in the engine's owner.
//! The front and the SDKs read the state's wire word (`OperationState::word`) and the outcome's `first` marker
//! (`engine::outcome::Outcome::is_first`) through these types; no second key or claim table stands here.

pub use engine::operation::{OperationRecord, OperationState, OperationStep};
pub use engine::outcome::First;
pub use trigger::claim::OperationKey;
