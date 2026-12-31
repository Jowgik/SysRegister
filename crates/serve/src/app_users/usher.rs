//! The front's own key for a token key.

use super::terms::Terms;
use crate::Opened;
use base::id::{self, Uuid};
use contract::place::KeyIds;
use contract::refusal::Refusal;
use contract::secret;
use contract::token::AppUsersBody;
use std::fmt;
use trigger::key::OriginKey;
use zeroize::Zeroizing;

/// The front's own key for a token key of one wall, with the token key's terms. Its seed is in no `Debug`, no reply and no log, and is
/// wiped when it is dropped.
pub struct Usher {
    pub(super) wall: Uuid,
    /// The token key's own unit on the platform wall.
    unit: Uuid,
    pub(super) ids: KeyIds,
    pub(super) terms: Terms,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
}

impl fmt::Debug for Usher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Usher").field("wall", &self.wall).field("unit", &self.unit).field("ids", &self.ids).field("terms", &self.terms).finish_non_exhaustive()
    }
}

impl Usher {
    /// A fresh usher of the wall `opened` for `terms`, to be kept as `unit`, the one unit the wall's token key has (`Front::token_key_unit`): its seed
    /// drawn, and its agent's, its origin's and its key's ids issued, now.
    ///
    /// # Errors
    /// `RandomUnread` when no seed can be drawn.
    pub(super) fn drawn(opened: &Opened, unit: Uuid, terms: Terms) -> Result<Self, Refusal> {
        Ok(Self { wall: opened.writer.wall(), unit, ids: KeyIds::new(id::issue(), id::issue(), id::issue()), terms, seed: secret::drawn()? })
    }

    /// The usher the platform wall keeps as `unit`: its wall, its ids, its terms and its opened seed.
    pub(crate) const fn of(wall: Uuid, unit: Uuid, ids: KeyIds, terms: Terms, seed: Zeroizing<[u8; secret::BYTES]>) -> Self {
        Self { wall, unit, ids, terms, seed }
    }

    /// This usher under the settings `settings`: its wall, its unit, its ids, its seed and its publishable id are the ones it has, so its
    /// agent stays the one that started its users.
    ///
    /// # Errors
    /// As `Terms::of`.
    pub(super) fn resettled(self, settings: AppUsersBody) -> Result<Self, Refusal> {
        let terms = Terms::of(settings,self.terms.key.publishable())?;
        Ok(Self { terms, ..self })
    }

    /// The token key's own unit on the platform wall.
    pub(crate) const fn unit(&self) -> Uuid {
        self.unit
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

#[cfg(test)]
#[path = "../../tests/doors/usher.rs"]
mod doors;
