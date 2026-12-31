//! The platform wall's taking of a kind, or of a later version of one, it was founded before: the `TokenKey` kind, the Administration kind,
//! and the `WebhookEndpoint`, `ReadinessRun` and `WallIssue` kinds (ADR 0023, Shape C).

use super::declarations::{administration_declarations, declarations, issue_declarations, readiness_declarations, token_declarations, webhook_endpoint_declarations};
use super::wall::Platform;
use crate::Opened;
use crate::deploy::standing_of;
use contract::refusal::Refusal;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::HeldKind;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;
use unit::records::Entity;
use unit::shelf::Version;

/// The reason of the operator's move to the `TokenKey` kind.
pub(super) const TOKEN_KEYS: &str = "moves to the TokenKey kind";

/// The reason of the operator's move to the Administration kind.
pub(super) const ADMINISTRATIONS: &str = "moves to the Administration kind";

/// The reason of the operator's move to the `WebhookEndpoint` kind.
pub(super) const WEBHOOK_ENDPOINTS: &str = "moves to the WebhookEndpoint kind";

/// The reason of the operator's move to the `ReadinessRun` kind.
pub(super) const READINESS_RUNS: &str = "moves to the ReadinessRun kind";

/// The reason of the operator's move to the `WallIssue` kind.
pub(super) const WALL_ISSUES: &str = "moves to the WallIssue kind";

impl Platform {
    /// The platform wall `opened` holding the `TokenKey`, Administration, `WebhookEndpoint`, `ReadinessRun` and `WallIssue` kinds, each as
    /// `kind_taken` takes it.
    ///
    /// # Errors
    /// As `kind_taken`.
    pub(super) async fn token_keys_taken(&self, live: &Walls, opened: &Opened) -> Result<(), Refusal> {
        self.kind_taken(live, opened, &self.kinds.token_key, token_declarations()?, TOKEN_KEYS).await?;
        self.kind_taken(live, opened, &self.kinds.administration, administration_declarations()?, ADMINISTRATIONS).await?;
        self.kind_taken(live, opened, &self.kinds.webhook_endpoint, webhook_endpoint_declarations()?, WEBHOOK_ENDPOINTS).await?;
        self.kind_taken(live, opened, &self.kinds.readiness_run, readiness_declarations()?, READINESS_RUNS).await?;
        self.kind_taken(live, opened, &self.kinds.wall_issue, issue_declarations()?, WALL_ISSUES).await
    }

    /// The platform wall `opened` holding `kind`: a wall founded before it, or holding an earlier version of it, declares the attributes
    /// of `declared` that it does not hold, in one act, and moves to the kind in the next, for `reason` (design.md 4.7: each version comes
    /// in by the wall's own move act). A start that stopped between the two is finished by the next one; a wall that holds the kind at
    /// this version is left as it is.
    ///
    /// # Errors
    /// `KindUnknown` when the wall holds a later version of the kind than this front knows; the refusals of the reads and of each act.
    async fn kind_taken(&self, live: &Walls, opened: &Opened, kind: &Version<Entity>, declared: Vec<FactDeclaration>, reason: &str) -> Result<(), Refusal> {
        let wall = opened.writer.wall();
        let held = crate::reading::carriages_of(live, opened).await?.in_force(wall)?;
        match held.in_force(kind.name()).map(HeldKind::version) {
            Some(version) if version == kind.version() => return Ok(()),
            Some(version) if version < kind.version() => {}
            Some(_later) => return Err(Refusal::KindUnknown),
            None => {}
        }
        self.attributes_taken(live, opened, kind.name(), declared).await?;
        let carried = Carried::moved_own(wall, kind, &declarations()?).map_err(EngineRefusal::Carry)?;
        let _moved = Refusal::applied(&opened.writer.apply(self.moving(reason, &carried)?).await?)?;
        Ok(())
    }

    /// The platform wall `opened` declaring, in one act, the attributes of `declared` that it does not hold, for the kind named `kind`,
    /// which states them: a move to a version is refused while the wall does not hold what the version states. A wall that holds each
    /// makes no act.
    ///
    /// # Errors
    /// The refusals of the read and of the act.
    pub(super) async fn attributes_taken(&self, live: &Walls, opened: &Opened, kind: &str, declared: Vec<FactDeclaration>) -> Result<(), Refusal> {
        if declared.is_empty() {
            return Ok(());
        }
        let standing = standing_of(live, opened).await?;
        let missing: Vec<_> = declared.into_iter().filter(|each| !standing.contains_key(&each.attribute())).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let mut declaring = DeclaringCommand::new(self.signer()?, format!("declares what the {kind} kind states"))?;
        for each in missing {
            declaring = declaring.declaring(Declare::Fact(each));
        }
        let _declared = Refusal::applied(&opened.writer.apply(Command::from(declaring)).await?)?;
        Ok(())
    }
}
