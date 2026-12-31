//! The proofs the front proves before it serves a request.

use crate::caller::Presented;
use crate::deploy::Deploy;
use crate::request::Parsed;
use action::operation::Operation;
use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::claim::Received;

impl Parsed {
    /// The proofs this request carries, each named by the one match on its route: none for an open route, the portal's key on the
    /// platform wall for a portal route, a deploy's two, the one of every other signed route. Each names the operation its route calls on
    /// the wall, the one the route's handler proves it for; an act's names none, since its command does and the writer judges it.
    ///
    /// # Errors
    /// The refusal of an act that carries no signed proof.
    pub(crate) fn proofs(&self, platform: Uuid) -> Result<Vec<Presented<'_>>, Refusal> {
        let calling = |wall: Uuid, received: &Received, calls: Operation| Presented::On { wall, received: Box::new(received.clone()), calls };
        let on = |wall: Uuid, received: &Received| calling(wall, received, Operation::Read);
        Ok(match self {
            Self::Contract | Self::Platform => Vec::new(),
            Self::Walls { received, .. }
            | Self::Founding { received, .. }
            | Self::Developer { received, .. }
            | Self::Products { received, .. }
            | Self::ProductsOf { received, .. }
            | Self::Members { received, .. }
            | Self::Live { received, .. }
            | Self::NewKey { received, .. }
            | Self::KeysOf { received, .. }
            | Self::EndKey { received, .. }
            | Self::Delete { received, .. }
            | Self::FrontTelemetry { received }
            | Self::Invited { received, .. }
            | Self::Rename { received, .. }
            | Self::Stop { received, .. }
            | Self::Restore { received, .. }
            | Self::RemoveMember { received, .. }
            | Self::AdminStop { received, .. }
            | Self::AdminRestore { received, .. }
            | Self::AdminDelete { received, .. }
            | Self::AdminRollback { received, .. }
            | Self::Operations { received, .. } => vec![on(platform, received)],
            Self::Acts { wall, act } => vec![Presented::Act { wall: *wall, received: Box::new(act.command().signed()?) }],
            Self::Deploy { project, deploy } => deploy.proofs(*project).into_iter().map(|(wall, received)| calling(wall, received, Deploy::CALLS)).collect(),
            Self::NamedAct { wall, asked } => vec![on(*wall, asked.received())],
            Self::NamedUnit { wall, read } => vec![on(*wall, read.received())],
            Self::Facts { wall, read } | Self::Replay { wall, read } | Self::Outcome { wall, read } | Self::Kinds { wall, read } | Self::Usage { wall, read } | Self::UnitVersions { wall, read } | Self::NodeMembers { wall, read } => vec![on(*wall, read.received())],
            Self::Heads { wall, read } => vec![on(*wall, read.read().received())],
            Self::KindDeclaring { wall, read } | Self::UnitsOf { wall, read } => vec![on(*wall, read.read().received())],
            Self::UnitsQueried { wall, read } => vec![on(*wall, read.received())],
            Self::Place { ask } => vec![Presented::Placed { ask }],
            Self::Effect { wall, received, .. }
            | Self::ActsList { wall, received, .. }
            | Self::ActsCount { wall, received, .. }
            | Self::UnitsPage { wall, received, .. }
            | Self::UnitsCount { wall, received, .. }
            | Self::WebhooksList { wall, received }
            | Self::WebhookAdd { wall, received, .. }
            | Self::WebhookEnable { wall, received, .. }
            | Self::ReadinessList { wall, received }
            | Self::ReadinessAdd { wall, received, .. }
            | Self::ExportAdd { wall, received, .. }
            | Self::ExportDump { wall, received, .. }
            | Self::VerifyAdd { wall, received, .. }
            | Self::Telemetry { wall, received }
            | Self::AgentKeys { wall, received, .. }
            | Self::UnitNodes { wall, received, .. }
            | Self::Grants { wall, received, .. }
            | Self::KindVersions { wall, received, .. }
            | Self::Statement { wall, received, .. }
            | Self::AsOf { wall, received, .. }
            | Self::Dated { wall, received, .. }
            | Self::Graph { wall, received, .. }
            | Self::TokenKeyAdd { wall, received, .. }
            | Self::TokenKeys { wall, received }
            | Self::TokenKeySettings { wall, received, .. } => vec![on(*wall, received)],
            Self::SignIn { wall, ask } => vec![Presented::SigningIn { wall: *wall, ask }],
        })
    }
}
