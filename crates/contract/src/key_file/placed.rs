//! Is the ids one wall's claims name, as the file's text holds them.

use crate::key_file::refusal::Refusal;
use crate::place::{KeyIds, Place};
use base::id::{self, Uuid};
use serde::{Deserialize, Serialize};
use trigger::key::KeyNamed;

/// The ids one wall's claims name with a key, as the file's text holds them.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    origin: String,
    id: String,
    agent: String,
    action: String,
}

impl Placed {
    /// The ids as text, as the file holds them.
    pub(super) fn of(place: &Place) -> Self {
        let ids = place.key();
        Self { origin: ids.named(&KeyNamed::Origin).to_string(), id: ids.named(&KeyNamed::Id).to_string(), agent: ids.named(&KeyNamed::Agent).to_string(), action: place.action().to_string() }
    }

    /// The place on `wall` these ids name.
    pub(super) fn parsed(&self, wall: Uuid) -> Result<Place, Refusal> {
        let parse = |text: &str| id::parse(text).map_err(Refusal::refused);
        Ok(Place::new(wall, KeyIds::new(parse(&self.origin)?, parse(&self.id)?, parse(&self.agent)?), parse(&self.action)?))
    }
}
