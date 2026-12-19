//! Is a key file, its text parsed.

use crate::key_file::refusal::Refusal;
use crate::place::Place;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::fmt;
use zeroize::Zeroizing;

/// A key file: its secret (private, no getter, wiped on drop), its public half, the origin and id it was made with and the place
/// of each wall it is placed on.
pub struct KeyFile {
    pub(super) secret: Zeroizing<Vec<u8>>,
    pub(super) public: Vec<u8>,
    pub(super) origin: Uuid,
    pub(super) id: Uuid,
    pub(super) walls: BTreeMap<Uuid, Place>,
}

impl fmt::Debug for KeyFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyFile").field("public", &self.public).field("origin", &self.origin).field("id", &self.id).field("walls", &self.walls).finish_non_exhaustive()
    }
}

impl KeyFile {
    /// The origin and the id the key was made with.
    #[must_use]
    pub const fn own(&self) -> (Uuid, Uuid) {
        (self.origin, self.id)
    }

    /// The key placed on `place.wall`.
    pub fn placed(&mut self, place: &Place) {
        let _before = self.walls.insert(place.wall(), place.clone());
    }

    /// The ids the key's claims name on `wall`.
    ///
    /// # Errors
    /// `WallUnknown` when the key is not placed on `wall`.
    pub fn place(&self, wall: Uuid) -> Result<Place, Refusal> {
        self.walls.get(&wall).cloned().ok_or(Refusal::WallUnknown)
    }

    /// The one wall the key is placed on (the portal's key, on the platform wall).
    ///
    /// # Errors
    /// `NotOneWall` when the key is placed on no wall or on more than one.
    pub fn only(&self) -> Result<Place, Refusal> {
        let mut walls = self.walls.values();
        match (walls.next(), walls.next()) {
            (Some(place), None) => Ok(place.clone()),
            (None, None | Some(_)) | (Some(_), Some(_)) => Err(Refusal::NotOneWall),
        }
    }
}
