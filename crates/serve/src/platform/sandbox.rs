//! The start of a developer's Sandbox unit.

use crate::Front;
use base::id::Uuid;
use contract::attributes::{DEVELOPER, PRODUCT, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::state::{self, State};
use engine::command::{FactAsk, Starting};
use record::fact::Stance;

impl Front {
    pub(super) fn sandbox_of(&self, product: Uuid, developer: Uuid, wall: Uuid) -> Result<Starting, Refusal> {
        Ok(Starting::of_version(&self.platform.kinds.sandbox)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(PRODUCT, state::id(product)?, Stance::Assert))
            .stating(FactAsk::new(DEVELOPER, state::id(developer)?, Stance::Assert))
            .stating(FactAsk::new(SANDBOX_WALL, state::id(wall)?, Stance::Assert)))
    }
}
