//! The stating of a wall's issue on the platform wall.

use super::attributes::{ISSUED_ENVIRONMENT, ISSUED_WALL};
use super::text::text;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::{self, State};
use contract::wire::Environment;
use engine::command::{FactAsk, Starting};
use record::fact::Stance;

impl Front {
    /// The issue of `wall` in `environment` stated on the platform wall in one act, a unit of the `WallIssue` kind, before the wall's
    /// founding act (ADR 0023, Shape C). The unit's id is the wall's own, so a wall has one issue: the platform wall's one writer orders the
    /// issues and refuses a second of the same wall. The act names the wall and its environment and no one who ordered it: `POST /v1/walls`
    /// names nobody.
    ///
    /// # Errors
    /// `EnvironmentUnknown` when the environment has no name on the wire; the refusal of the act, a wall issued already among them.
    pub(crate) async fn issue_stated(&self, wall: Uuid, environment: &Environment) -> Result<(), Refusal> {
        // The environment's name has one declaration, the contract's own form of it, so it is read from there.
        let written = serde_json::to_value(environment).map_err(|_unwritten| Refusal::EnvironmentUnknown)?;
        let named = written.as_str().ok_or(Refusal::EnvironmentUnknown)?;
        let platform = &self.platform;
        let unit = Starting::of_version_as(&platform.kinds.wall_issue, wall)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(ISSUED_WALL, state::id(wall)?, Stance::Assert))
            .stating(FactAsk::new(ISSUED_ENVIRONMENT, text(named)?, Stance::Assert));
        let opened = self.opened(platform.wall()).await?;
        let _issued = Refusal::applied(&opened.writer.apply(platform.command("issues a wall")?.starting(unit)).await?)?;
        Ok(())
    }
}
