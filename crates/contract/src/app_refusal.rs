//! App-declared refusals, owned apart from the engine's rule refusals.
//!
//! The types live once in the engine (`engine::app_refusal`) and are offered here without a copy: a refusal the application
//! declares, with its actor, reason, count, first time and last time, recorded by the one refusal owner.

pub use engine::app_refusal::AppRefusal;
