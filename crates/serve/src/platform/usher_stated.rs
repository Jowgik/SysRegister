//! The stating of a token key on the platform wall.

use super::attributes::{TOKEN_AGENT, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL};
use crate::Front;
use crate::app_users::Usher;
use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::{self, State};
use engine::command::{FactAsk, Starting};
use record::fact::Stance;
use trigger::key::KeyNamed;

impl Front {
    /// `usher` stated on the platform wall in one act, its seed sealed by the engine as a keeper's is (ADR 0005 section 4), and `maker`, the
    /// agent of its wall whose signed request asked for it.
    ///
    /// # Errors
    /// The refusal of the act.
    pub(crate) async fn usher_stated(&self, usher: &Usher, maker: Uuid) -> Result<(), Refusal> {
        let platform = &self.platform;
        let mut unit = Starting::of_version(&platform.kinds.token_key)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(TOKEN_SETTINGS, FactValue::bytes(&usher.terms().written()?)?, Stance::Assert))
            .stating(FactAsk::new(TOKEN_SECRET, FactValue::bytes(usher.sealed().as_slice())?, Stance::Assert));
        let ids = usher.ids();
        for (attribute, named) in [
            (TOKEN_WALL, usher.wall()),
            (TOKEN_PUBLISHABLE, usher.terms().key().publishable()),
            (TOKEN_AGENT, ids.named(KeyNamed::Agent)),
            (TOKEN_ORIGIN, ids.named(KeyNamed::Origin)),
            (TOKEN_KEY, ids.named(KeyNamed::Id)),
            (TOKEN_MAKER, maker),
        ] {
            unit = unit.stating(FactAsk::new(attribute, state::id(named)?, Stance::Assert));
        }
        let opened = self.opened(platform.wall()).await?;
        let _kept = Refusal::applied(&opened.writer.apply(platform.command("keeps a token key and the engine's own key for it, sealed by the key service")?.starting(unit)).await?)?;
        Ok(())
    }
}
