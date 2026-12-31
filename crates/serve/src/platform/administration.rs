//! A product wall's platform administration agent, kept on the platform wall (ADR 0017; founder, 2026-12-21: "then C").

use super::attributes::{ADMINISTERED_WALL, ADMINISTRATION_AGENT, ADMINISTRATION_SECRET};
use super::stated::Stated;
use super::wall::Platform;
use crate::keeper::{Administrator, Keeper};
use crate::{Front, Opened};
use base::fact::FactValue;
use base::id::{self, Uuid};
use contract::attributes::PRODUCT;
use contract::refusal::Refusal;
use contract::secret;
use contract::state::{self, State};
use engine::command::{FactAsk, Starting};
use record::fact::{FactRow, Stance};

impl Front {
    /// The administration agent of the product wall `wall`, its seed opened by the key service, when the platform wall keeps one: the
    /// one Administration unit that states the wall, read by its current facts, the seed among them as the engine sealed it.
    ///
    /// # Errors
    /// `PlatformSecretMalformed` for two units that state the wall, or one that states no agent or no seed; the refusals of the reads and
    /// of the key service.
    pub(crate) async fn administrator_of(&self, wall: Uuid) -> Result<Option<Administrator>, Refusal> {
        let units: Vec<Uuid> = self.units_stating(ADMINISTERED_WALL, wall).await?.into_iter().collect();
        let unit = match units.as_slice() {
            [] => return Ok(None),
            [unit] => *unit,
            [_first, _second, ..] => return Err(Refusal::PlatformSecretMalformed),
        };
        let opened = self.opened(self.platform.wall()).await?;
        let rows = self.live.current_facts(&opened.writer, unit).await?;
        let current: Vec<&FactRow<base::mark::Read>> = rows.iter().filter(|row| matches!(row.stance(), Stance::Assert)).collect();
        let facts: std::collections::BTreeMap<Uuid, FactValue> = current.iter().map(|row| (row.attribute(), row.value().clone())).collect();
        let agent = Stated::of(&facts, ADMINISTRATION_AGENT).id()?.ok_or(Refusal::PlatformSecretMalformed)?;
        let secrets: Vec<&FactRow<base::mark::Read>> = current.iter().filter(|row| row.attribute() == ADMINISTRATION_SECRET).copied().collect();
        let [sealed] = secrets.as_slice() else { return Err(Refusal::PlatformSecretMalformed) };
        let seed = Platform::opened_seed(self.keys.as_ref(), self.platform.wall(), sealed).await?;
        Ok(Some(Administrator::of(wall, agent, seed)))
    }

    /// The administration agent of the wall `opened` of the product `keeper` holds: the one the platform wall keeps, or a new one stated there first, its
    /// agent's id issued and its seed drawn and sealed by the engine, before any act on the wall names it, so no wall holds an
    /// administration agent the platform lost.
    ///
    /// # Errors
    /// The refusals of `administrator_of` and of the act.
    pub(crate) async fn administrator_held(&self, keeper: &Keeper, opened: &Opened) -> Result<Administrator, Refusal> {
        let (product, wall) = (keeper.product(), opened.writer.wall());
        if let Some(held) = self.administrator_of(wall).await? {
            return Ok(held);
        }
        let made = Administrator::of(wall, id::issue(), secret::drawn()?);
        let platform = &self.platform;
        let unit = Starting::of_version(&platform.kinds.administration)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(PRODUCT, state::id(product)?, Stance::Assert))
            .stating(FactAsk::new(ADMINISTERED_WALL, state::id(wall)?, Stance::Assert))
            .stating(FactAsk::new(ADMINISTRATION_AGENT, state::id(made.agent())?, Stance::Assert))
            .stating(FactAsk::new(ADMINISTRATION_SECRET, FactValue::bytes(made.sealed().as_slice())?, Stance::Assert));
        let opened = self.opened(platform.wall()).await?;
        let _kept = Refusal::applied(&opened.writer.apply(platform.command("keeps a product wall's platform administration agent, its seed sealed by the key service")?.starting(unit)).await?)?;
        Ok(made)
    }
}

#[cfg(test)]
#[path = "../../tests/doors/administrator.rs"]
mod doors;
