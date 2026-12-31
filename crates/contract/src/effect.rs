//! Typed transaction effects and their durable outbox, as the contract offers them to the front and the SDKs.
//!
//! The types live once in the engine (`engine::effect`) and are offered here without a copy: reserve, confirm and release
//! under the operation identity `trigger::claim::OperationKey`, the single-use applied permit confirmation issues, the
//! outbox row's claim ownership and expiry, and the reconciled and declined settlements matching the operation states.

pub use engine::effect::{
    AppliedPermit, EffectAct, EffectAnswer, EffectChange, EffectEventRow, EffectRecord, EffectState, EffectStep, Effects,
    OutboxAnswer, OutboxEventRow, OutboxRecord, OutboxState, OutboxStep,
};
