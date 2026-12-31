//! The finding of a wall's token keys on the platform wall.

use super::attributes::{TOKEN_AGENT, TOKEN_KEY, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL};
use super::stated::Stated;
use super::wall::Platform;
use crate::Front;
use crate::app_users::{Terms, Usher};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use engine::read::Read;
use record::fact::FactRow;
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// Every token key of `wall`, its seed opened by the key service.
    ///
    /// # Errors
    /// As `usher_of`.
    pub(crate) async fn ushers_of(&self, wall: Uuid) -> Result<Vec<Usher>, Refusal> {
        let mut ushers = Vec::new();
        for unit in self.units_stating(TOKEN_WALL, wall).await? {
            ushers.push(self.usher_of(wall, unit).await?);
        }
        Ok(ushers)
    }

    /// The token key of `wall` whose publishable id is `publishable`.
    ///
    /// # Errors
    /// `TokenKeyUnknown` when the platform wall states none, or states it of another wall; as `usher_of`.
    pub(crate) async fn usher_named(&self, wall: Uuid, publishable: Uuid) -> Result<Usher, Refusal> {
        let unit = self.units_stating(TOKEN_PUBLISHABLE, publishable).await?.into_iter().next().ok_or(Refusal::TokenKeyUnknown)?;
        if Stated::of(&self.platform_facts(unit).await?, TOKEN_WALL).id()? != Some(wall) {
            return Err(Refusal::TokenKeyUnknown);
        }
        self.usher_of(wall, unit).await
    }

    /// The token key of `wall` the platform's unit `unit` states.
    ///
    /// # Errors
    /// `PlatformSecretMalformed` for a unit that lacks one of its facts; the refusals of `Platform::opened_seed` and of reading the facts.
    async fn usher_of(&self, wall: Uuid, unit: Uuid) -> Result<Usher, Refusal> {
        let facts = self.platform_facts(unit).await?;
        let stated = |attribute: Uuid| Stated::of(&facts, attribute).id()?.ok_or(Refusal::PlatformSecretMalformed);
        let ids = KeyIds::new(stated(TOKEN_ORIGIN)?, stated(TOKEN_KEY)?, stated(TOKEN_AGENT)?);
        let settings = facts.get(&TOKEN_SETTINGS).ok_or(Refusal::PlatformSecretMalformed)?.bytes_or(Refusal::PlatformSecretMalformed)?;
        let terms = Terms::read(settings, stated(TOKEN_PUBLISHABLE)?)?;
        let opened = self.opened(self.platform.wall()).await?;
        let asked = Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(unit)).equals(FactColumn::Attribute, Cell::Id(TOKEN_SECRET));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        let [sealed] = rows.as_slice() else { return Err(Refusal::PlatformSecretMalformed) };
        let seed = Platform::opened_seed(self.keys.as_ref(), self.platform.wall(), sealed).await?;
        Ok(Usher::of(wall, unit, ids, terms, seed))
    }
}
