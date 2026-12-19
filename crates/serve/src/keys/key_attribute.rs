//! The attribute that states an environment's key on the platform wall.

use crate::deploy::Target;
use crate::platform::{PRODUCTION_KEY, SANDBOX_KEY};
use base::id::Uuid;

impl Target {
    /// The attribute of a Key unit on the platform wall that states the id of the developer's key of this environment.
    pub(crate) const fn key_attribute(&self) -> Uuid {
        match self {
            Self::Sandbox => SANDBOX_KEY,
            Self::Production => PRODUCTION_KEY,
        }
    }
}
