//! Is an issued wall with the one who signs its founding.

pub mod body;
mod parsing;
pub mod signing;

use crate::wire::wall_founding::signing::Signing;
use base::id::Uuid;

/// A wall issued by `POST /v1/walls` and who signs its founding.
#[derive(Debug)]
pub struct WallFounding {
    /// The wall.
    wall: Uuid,
    /// Who signs its founding act.
    signing: Signing,
}

impl WallFounding {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// Who signs the founding, and the founding itself when the developer did.
    #[must_use]
    pub fn into_signing(self) -> Signing {
        self.signing
    }

    /// Who signs the founding.
    #[must_use]
    pub const fn signing(&self) -> &Signing {
        &self.signing
    }
}
