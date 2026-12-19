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
        | Parsed::ReadinessAdd { .. }
        | Parsed::ExportAdd { .. }
        | Parsed::FrontTelemetry { .. } => Counted::None,
        Parsed::Invited { .. } | Parsed::Rename { .. } | Parsed::Stop { .. } | Parsed::Restore { .. } | Parsed::RemoveMember { .. } => Counted::None,
        Parsed::AgentKeys { .. } => Counted::Reads,
        Parsed::Acts { .. } => Counted::Acts,
        Parsed::ActsCount { .. } | Parsed::UnitsPage { .. } | Parsed::UnitsCount { .. } => Counted::Reads,
        Parsed::NamedUnit { .. }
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
        | Parsed::Telemetry { .. } => Counted::Reads,
        Parsed::UnitNodes { .. } | Parsed::Grants { .. } | Parsed::KindVersions { .. } | Parsed::Statement { .. } | Parsed::AsOf { .. } | Parsed::Dated { .. } => Counted::Reads,
        Parsed::Operations { .. } => Counted::None,
        Parsed::TokenKeys { .. } => Counted::Reads,
        Parsed::TokenKeyAdd { .. } | Parsed::SignIn { .. } => Counted::None,
    }
}
