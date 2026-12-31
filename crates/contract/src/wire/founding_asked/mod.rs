//! Is the request that founds a wall, read.

pub mod body;
pub mod named;
mod parsing;

use crate::wire::founding::Founding;
use crate::wire::founding_asked::named::Named;

/// `POST /v1/walls/{wall}/founding` read: the founding and the environment the body names.
#[derive(Debug)]
pub struct FoundingAsked {
    founding: Founding,
    environment: Named,
}

impl FoundingAsked {
    /// The founding and the environment the body names.
    #[must_use]
    pub fn into_parts(self) -> (Founding, Named) {
        (self.founding, self.environment)
    }
}
