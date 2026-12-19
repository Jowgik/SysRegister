//! The stating of a product's keeper on the platform wall.

use super::attributes::{KEEPER_SECRET, KEYHOLDER};
use crate::Front;
use crate::keeper::Keeper;
use base::fact::FactValue;
use contract::attributes::{PRODUCT, PROJECT_WALL};
use contract::refusal::Refusal;
use contract::state::{self, State};
use engine::command::{FactAsk, Starting};
use record::fact::Stance;

impl Front {
    /// `keeper` stated on the platform wall, its seed sealed by the engine, before the wall it founds.
    ///
    /// # Errors
    /// The refusal of the act.
    pub(crate) async fn keeper_stated(&self, keeper: Keeper) -> Result<Keeper, Refusal> {
        let platform = &self.platform;
        let unit = Starting::of_version(&platform.kinds.keeper)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(PRODUCT, state::id(keeper.product())?, Stance::Assert))
            .stating(FactAsk::new(PROJECT_WALL, state::id(keeper.project())?, Stance::Assert))
            .stating(FactAsk::new(KEYHOLDER, state::id(keeper.holder())?, Stance::Assert))
            .stating(FactAsk::new(KEEPER_SECRET, FactValue::bytes(keeper.sealed().as_slice())?, Stance::Assert));
        let opened = self.opened(platform.wall()).await?;
        let _kept = Refusal::applied(&opened.writer.apply(platform.command("keeps the engine's own key of a project, sealed by the key service")?.starting(unit)).await?)?;
        Ok(keeper)
    }
}
