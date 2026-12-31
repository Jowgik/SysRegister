//! The platform wall, as the front holds it.

use super::kinds::Kinds;
use base::id::Uuid;
use contract::place::Place;
use contract::secret;
use zeroize::Zeroizing;

/// The platform wall: where the operator's key signs (the wall, the operator's origin, key and agent, and its action), the
/// operator's secret (sealed by the key service in the wall's Operator unit and opened at a start, held in this process while it
/// runs), the portal's key id, and the kinds it declared.
pub struct Platform {
    pub(super) place: Place,
    pub(super) secret: Zeroizing<[u8; secret::BYTES]>,
    pub(super) portal: Uuid,
    pub(super) kinds: Kinds,
}

impl std::fmt::Debug for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Platform").field("place", &self.place).field("secret", &"redacted").field("portal", &self.portal).field("kinds", &self.kinds).finish()
    }
}

impl Platform {
    pub(crate) const fn wall(&self) -> Uuid {
        self.place.wall()
    }
}
