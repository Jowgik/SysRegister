//! The claims a gate proves before it wakes a paused product.

use crate::request::Parsed;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Parsed {
    /// The same proofs, each with the wall it proves for, the received claim itself: what the gate proves before it wakes a paused
    /// product (`control::prove`). The place ask's wall is the product's platform facts, which a paused product does not answer, so it
    /// carries no proof here and the gate refuses it rather than wake unproven.
    ///
    /// # Errors
    /// The refusal of an act that carries no signed proof.
    pub fn received(&self, platform: Uuid) -> Result<Vec<(Uuid, trigger::claim::Received)>, Refusal> {
        let on = |wall: Uuid, received: &trigger::claim::Received| (wall, received.clone());
        Ok(match self {
            // A sign-in's proof is its ID token, which the woken front checks: it wakes the product as a read of its contract does.
            Self::Contract | Self::Platform | Self::Place { .. } | Self::SignIn { .. } => Vec::new(),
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
            Self::Acts { wall, act } => vec![(*wall, act.command().signed()?)],
            Self::Deploy { project, deploy } => deploy.proofs(*project).into_iter().map(|(wall, received)| (wall, received.clone())).collect(),
            Self::NamedAct { wall, asked } => vec![on(*wall, asked.received())],
            Self::NamedUnit { wall, read } => vec![on(*wall, read.received())],
            Self::Facts { wall, read } | Self::Replay { wall, read } | Self::Outcome { wall, read } | Self::Kinds { wall, read } | Self::Usage { wall, read } | Self::UnitVersions { wall, read } | Self::NodeMembers { wall, read } => vec![on(*wall, read.received())],
            Self::Heads { wall, read } => vec![on(*wall, read.read().received())],
            Self::KindDeclaring { wall, read } | Self::UnitsOf { wall, read } => vec![on(*wall, read.read().received())],
            Self::UnitsQueried { wall, read } => vec![on(*wall, read.received())],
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
        })
    }
}
