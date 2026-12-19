//! What the front holds of a wall that waits for its founding.

use contract::wire::Environment;
use engine::walls::Foundation;

/// A wall issued and not founded yet: its environment and the engine's foundation.
#[derive(Debug)]
pub struct Pending {
    pub(crate) environment: Environment,
    pub(crate) foundation: Foundation,
}
