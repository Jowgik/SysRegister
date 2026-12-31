//! A developer's key that the front placed.

use super::half::Half;
use super::home::Home;
use crate::deploy::Target;
use base::id::Uuid;

/// A key of a developer that the front placed: its product, its environment, its public half, its project wall and the wall of its
/// environment.
#[derive(Debug, Clone)]
pub struct Placed {
    pub(super) product: Uuid,
    pub(super) target: Target,
    pub(super) half: Half,
    pub(super) project: Home,
    pub(super) environment: Option<Home>,
}
