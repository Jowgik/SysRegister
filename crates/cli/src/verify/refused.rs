//! Gives a check's refusal as the command's failure.

use crate::Failure;
use engine::kind_rules::refusal::Rule;
use engine::refusal::Refusal as EngineRefusal;

/// The seal's refusal, with its own code, through the engine's.
pub(super) fn sealed(refusal: seal::refusal::Refusal) -> Failure {
    Failure::refused(EngineRefusal::from(refusal))
}

/// The kind rules' refusal, with its own code, through the engine's.
pub(super) fn ruled(rule: Rule) -> Failure {
    Failure::refused(EngineRefusal::from(rule))
}
