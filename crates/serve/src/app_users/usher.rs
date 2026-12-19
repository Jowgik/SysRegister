//! The front's own key for a token key.

use super::terms::Terms;
use base::id::{self, Uuid};
use contract::place::KeyIds;
use contract::refusal::Refusal;
use contract::secret;
use std::fmt;
use trigger::key::OriginKey;
use zeroize::Zeroizing;

/// The front's own key for a token key of one wall, with the token key's terms. Its seed is in no `Debug`, no reply and no log, and is
/// wiped when it is dropped.
pub struct Usher {
    pub(super) wall: Uuid,
    pub(super) ids: KeyIds,
    pub(super) terms: Terms,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
}

impl fmt::Debug for Usher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Usher").field("wall", &self.wall).field("ids", &self.ids).field("terms", &self.terms).finish_non_exhaustive()
    }
}

impl Usher {
    /// A fresh usher of `wall` for `terms`: its seed drawn, and its agent's, its origin's and its key's ids issued, now.
    ///
    /// # Errors
    /// `RandomUnread` when no seed can be drawn.
    pub(super) fn drawn(wall: Uuid, terms: Terms) -> Result<Self, Refusal> {
        Ok(Self { wall, ids: KeyIds::new(id::issue(), id::issue(), id::issue()), terms, seed: secret::drawn()? })
    }

    /// The usher the platform wall keeps: its wall, its ids, its terms and its opened seed.
    pub(crate) const fn of(wall: Uuid, ids: KeyIds, terms: Terms, seed: Zeroizing<[u8; secret::BYTES]>) -> Self {
        Self { wall, ids, terms, seed }
    }

    /// The wall whose users it signs in.
    pub(crate) const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The ids its key is named by on the wall.
    pub(crate) const fn ids(&self) -> &KeyIds {
        &self.ids
    }

    /// The token key's terms.
    pub(crate) const fn terms(&self) -> &Terms {
        &self.terms
    }

    /// The seed, for the one act that states it on the platform wall.
    pub(crate) const fn sealed(&self) -> &Zeroizing<[u8; secret::BYTES]> {
        &self.seed
    }

    /// The public half, as the wall's begin-key act names it.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed.
    pub(super) fn public(&self) -> Result<[u8; secret::BYTES], Refusal> {
        Ok(OriginKey::public_of(self.seed.as_slice())?)
    }
}
