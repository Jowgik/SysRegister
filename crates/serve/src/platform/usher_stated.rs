//! The stating of a token key on the platform wall.

use super::attributes::{TOKEN_AGENT, TOKEN_KEY, TOKEN_MAKER, TOKEN_ORIGIN, TOKEN_PUBLISHABLE, TOKEN_SECRET, TOKEN_SETTINGS, TOKEN_WALL};
use crate::Front;
use crate::app_users::Usher;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use contract::refusal::Refusal;
use contract::state::{self, State};
use engine::cause::Cause;
use engine::command::{FactAsk, Starting};
use engine::refusal::Refusal as EngineRefusal;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use trigger::key::KeyNamed;

/// Names the unit the tag is made over, so it is no row's and no other use's.
const TOKEN_KEY_TAG: &str = "platform.token_key";

impl Front {
    /// The one unit of the platform wall the token key of `wall` has: made from the wall under the platform wall's own key, so two asks for
    /// one wall name one unit and the platform wall's one writer starts it once, and no one outside the key service can name it before.
    ///
    /// # Errors
    /// `WallKeyUnavailable`; the abstract unit's refusals of the leaf and the id.
    pub(crate) async fn token_key_unit(&self, wall: Uuid) -> Result<Uuid, Refusal> {
        let leaf = Domain::Action.leaf(&[Field::Text(TOKEN_KEY_TAG.into()), Field::Id(wall)])?;
        let tag = self.keys.wall_key(self.platform.wall()).await?.tag(&leaf).map_err(EngineRefusal::from)?;
        Ok(id::derive(tag, id::micros(wall)?)?)
    }

    /// `usher` stated on the platform wall in one act, its seed sealed by the engine as a keeper's is (ADR 0005 section 4), and `maker`, the
    /// agent of its wall whose signed request asked for it. Two asks at once are decided by the platform wall's writer, in its turn: the
    /// unit is the wall's one (`token_key_unit`), and a unit starts once. A token key kept before its unit was made from its wall has a
    /// unit of another id, so it is found by the wall it states; none is made that way any more, so that read races with nothing.
    ///
    /// # Errors
    /// `TokenKeyHeld` when the wall has its token key; the refusals of the read; every other refusal of the act.
    pub(crate) async fn usher_stated(&self, usher: &Usher, maker: Uuid) -> Result<(), Refusal> {
        if !self.units_stating(TOKEN_WALL, usher.wall()).await?.is_empty() {
            return Err(Refusal::TokenKeyHeld);
        }
        let platform = &self.platform;
        let mut unit = Starting::of_version_as(&platform.kinds.token_key, usher.unit())?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(TOKEN_SETTINGS, FactValue::bytes(&usher.terms().written()?)?, Stance::Assert))
            .stating(FactAsk::new(TOKEN_SECRET, FactValue::bytes(usher.sealed().as_slice())?, Stance::Assert));
        let ids = usher.ids();
        for (attribute, named) in [
            (TOKEN_WALL, usher.wall()),
            (TOKEN_PUBLISHABLE, usher.terms().key().publishable()),
            (TOKEN_AGENT, ids.named(&KeyNamed::Agent)),
            (TOKEN_ORIGIN, ids.named(&KeyNamed::Origin)),
            (TOKEN_KEY, ids.named(&KeyNamed::Id)),
            (TOKEN_MAKER, maker),
        ] {
            unit = unit.stating(FactAsk::new(attribute, state::id(named)?, Stance::Assert));
        }
        let opened = self.opened(platform.wall()).await?;
        match Refusal::applied(&opened.writer.apply(platform.command("keeps a token key and the engine's own key for it, sealed by the key service")?.starting(unit)).await?) {
            Ok(_kept) => Ok(()),
            // The act starts one unit, the wall's token key, so the unit that started before is that one.
            Err(Refusal::Refused(Cause::Record(RecordRefusal::UnitAlreadyStarted))) => Err(Refusal::TokenKeyHeld),
            Err(refused) => Err(refused),
        }
    }
}
