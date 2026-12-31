//! What is left of a deploy.

use super::ends::Ends;
use super::step::StepAnswer;

/// What is left of a deploy: the steps to sign, in the order they apply, the kinds waiting for the sealer, and the ends of the wall's kinds
/// beside the file's.
#[derive(Debug)]
pub struct Planned {
    pub(super) next: Vec<StepAnswer>,
    pub(super) sealing: Vec<String>,
    pub(super) ends: Ends,
}
