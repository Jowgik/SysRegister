//! The founding of the platform wall on a live database that holds none.

use super::attributes::OPERATOR_SECRET;
use super::closes::CLOSES;
use super::declarations::declarations;
use super::kinds::Kinds;
use super::token_keys_taken::{ADMINISTRATIONS, READINESS_RUNS, TOKEN_KEYS, WALL_ISSUES, WEBHOOK_ENDPOINTS};
use super::wall::Platform;
use crate::Opened;
use base::fact::FactValue;
use base::id;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::refusal::Refusal;
use contract::secret;
use contract::state::State;
use contract::wire::Environment;
use engine::command::{FactAsk, Starting};
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;
use engine::writer::Clock;
use record::fact::Stance;

impl Platform {
    /// The platform wall founded on `live` by a fresh operator, its kinds taken into force by its own moves and the portal's key
    /// `portal` registered.
    pub(crate) async fn found(live: &Walls, portal: &[u8]) -> Result<(Self, Opened), Refusal> {
        let foundation = live.foundation(Clock::System).await?;
        let wall = foundation.wall();
        let founder = Founder::of(wall)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let platform = Self { place, secret: secret::drawn()?, portal: id::issue(), kinds: Kinds::of(wall)? };
        let every = declarations()?;
        let founding = founder.command(platform.signer()?, "founds Jowgik's platform wall", &every)?;
        let public = platform.origin_key()?.public();
        let (writer, outcome) = live.found(foundation, public, founding).await?;
        let _founded = Refusal::applied(&outcome)?;
        let opened = Opened { environment: Environment::Live, writer };
        let kinds = &platform.kinds;
        // The platform wall is its own project, so it holds each version it declares and puts it in force by its own move, carrying
        // no other wall's declaring act (design.md 4.7: "each wall verifies alone"). A declaring act alone is a definition, so a
        // start under it is refused JG1253 until this move.
        let carried = [
            ("moves to the Developer kind", Carried::moved_own(wall, &kinds.developer, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Organization kind", Carried::moved_own(wall, &kinds.organization, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Membership kind", Carried::moved_own(wall, &kinds.membership, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Product kind", Carried::moved_own(wall, &kinds.product_first, &every).map_err(EngineRefusal::Carry)?),
            (CLOSES, Carried::moved_own(wall, &kinds.product, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Sandbox kind", Carried::moved_own(wall, &kinds.sandbox, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Operator kind", Carried::moved_own(wall, &kinds.operator, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Keeper kind", Carried::moved_own(wall, &kinds.keeper, &every).map_err(EngineRefusal::Carry)?),
            ("moves to the Key kind", Carried::moved_own(wall, &kinds.key, &every).map_err(EngineRefusal::Carry)?),
            (TOKEN_KEYS, Carried::moved_own(wall, &kinds.token_key, &every).map_err(EngineRefusal::Carry)?),
            (ADMINISTRATIONS, Carried::moved_own(wall, &kinds.administration, &every).map_err(EngineRefusal::Carry)?),
            (WEBHOOK_ENDPOINTS, Carried::moved_own(wall, &kinds.webhook_endpoint, &every).map_err(EngineRefusal::Carry)?),
            (READINESS_RUNS, Carried::moved_own(wall, &kinds.readiness_run, &every).map_err(EngineRefusal::Carry)?),
            (WALL_ISSUES, Carried::moved_own(wall, &kinds.wall_issue, &every).map_err(EngineRefusal::Carry)?),
        ];
        for (reason, version) in carried {
            let _moved = Refusal::applied(&opened.writer.apply(platform.moving(reason, &version)?).await?)?;
        }
        let portal_key = platform.portal_key(portal)?;
        let _registered = Refusal::applied(&opened.writer.apply(platform.command("registers the portal's key")?.beginning_key(portal_key)).await?)?;
        // The last act of the founding, so a founding that stopped before it leaves a wall no restart reads as the platform: the
        // engine seals the secret (the key service holds its key, the record only the ciphertext), and this fact is what a restart
        // finds the platform wall by and opens the secret from (`stored`).
        let operator = Starting::of_version(&kinds.operator)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(OPERATOR_SECRET, FactValue::bytes(platform.secret.as_slice())?, Stance::Assert));
        let _kept = Refusal::applied(&opened.writer.apply(platform.command("keeps the operator's secret, sealed by the key service")?.starting(operator)).await?)?;
        Ok((platform, opened))
    }
}
