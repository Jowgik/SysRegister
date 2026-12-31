//! The counter class of every route.

use super::counted::Counted;
use crate::Parsed;

/// The counter class of one request, from its parsed route.
pub(crate) fn counted_of(parsed: &Parsed) -> Counted {
    match parsed {
        Parsed::Contract
        | Parsed::Platform
        | Parsed::Walls { .. }
        | Parsed::Founding { .. }
        | Parsed::Deploy { .. }
        | Parsed::Developer { .. }
        | Parsed::Products { .. }
        | Parsed::ProductsOf { .. }
        | Parsed::Members { .. }
        | Parsed::Live { .. }
        | Parsed::NewKey { .. }
        | Parsed::KeysOf { .. }
        | Parsed::EndKey { .. }
        | Parsed::Delete { .. }
        | Parsed::NamedAct { .. }
        | Parsed::Place { .. }
        | Parsed::WebhookAdd { .. }
        | Parsed::WebhookEnable { .. }
        | Parsed::ReadinessAdd { .. }
        | Parsed::ExportAdd { .. }
        | Parsed::FrontTelemetry { .. }
        | Parsed::Invited { .. }
        | Parsed::Rename { .. }
        | Parsed::Stop { .. }
        | Parsed::Restore { .. }
        | Parsed::AdminStop { .. }
        | Parsed::AdminRestore { .. }
        | Parsed::AdminDelete { .. }
        | Parsed::AdminRollback { .. }
        | Parsed::RemoveMember { .. }
        | Parsed::Operations { .. }
        | Parsed::TokenKeyAdd { .. }
        | Parsed::TokenKeySettings { .. }
        | Parsed::SignIn { .. } => Counted::None,
        Parsed::Acts { .. } | Parsed::Effect { .. } => Counted::Acts,
        Parsed::AgentKeys { .. }
        | Parsed::ActsCount { .. }
        | Parsed::UnitsPage { .. }
        | Parsed::UnitsCount { .. }
        | Parsed::NamedUnit { .. }
        | Parsed::Facts { .. }
        | Parsed::Replay { .. }
        | Parsed::Outcome { .. }
        | Parsed::Kinds { .. }
        | Parsed::Usage { .. }
        | Parsed::Heads { .. }
        | Parsed::KindDeclaring { .. }
        | Parsed::UnitVersions { .. }
        | Parsed::UnitsQueried { .. }
        | Parsed::UnitsOf { .. }
        | Parsed::NodeMembers { .. }
        | Parsed::ActsList { .. }
        | Parsed::WebhooksList { .. }
        | Parsed::ReadinessList { .. }
        | Parsed::ExportDump { .. }
        | Parsed::VerifyAdd { .. }
        | Parsed::Telemetry { .. }
        | Parsed::UnitNodes { .. }
        | Parsed::Grants { .. }
        | Parsed::KindVersions { .. }
        | Parsed::Statement { .. }
        | Parsed::AsOf { .. }
        | Parsed::Dated { .. }
        | Parsed::Graph { .. }
        | Parsed::TokenKeys { .. } => Counted::Reads,
    }
}
