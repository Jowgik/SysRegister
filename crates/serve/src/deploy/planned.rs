//! What is left of a deploy.

use super::step::StepAnswer;

/// What is left of a deploy: the steps to sign, in the order they apply, and the kinds waiting for the sealer.
#[derive(Debug)]
pub struct Planned {
    pub(super) next: Vec<StepAnswer>,
    pub(super) sealing: Vec<String>,
}
