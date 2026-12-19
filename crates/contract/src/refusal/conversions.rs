//! Takes the refusal of a unit below as the front's.

use crate::definitions::Refused;
use crate::refusal::Refusal;
use crate::service::Refusal as ServiceRefusal;
use crate::webhook::AddressRefused;
use base::refusal::Refusal as UnitRefusal;
use engine::declaration::refusal::FactRefusal;
use engine::refusal::Refusal as EngineRefusal;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use seal::refusal::Refusal as SealRefusal;
use trigger::refusal::Refusal as TriggerRefusal;
use unit::refusal::Refusal as KindRefusal;

impl From<UnitRefusal> for Refusal {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Unit(refusal)
    }
}

impl From<TriggerRefusal> for Refusal {
    fn from(refusal: TriggerRefusal) -> Self {
        Self::Trigger(refusal)
    }
}

impl From<EngineRefusal> for Refusal {
    /// A developer's body the engine refused as no body is the developer's to fix, not a failure of the engine: it keeps its own case.
    fn from(refusal: EngineRefusal) -> Self {
        if let EngineRefusal::Body(body) = refusal {
            return Self::Body(body);
        }
        // A transaction that wrote no action, and a head the sealer has not written yet, are what the asker named, not a failure of the engine.
        if matches!(refusal, EngineRefusal::TransactionWroteNoAction) {
            return Self::ActionUnknown;
        }
        if matches!(refusal, EngineRefusal::Seal(SealRefusal::HeadNotWritten)) {
            return Self::HeadUnknown;
        }
        // A read by an agent holding no read grant is the agent's to make a grant for, not a failure of the engine: it keeps the
        // node unit's own case and code (JG1032).
        if matches!(refusal, EngineRefusal::Node(NodeRefusal::NotGranted)) {
            return Self::Node(NodeRefusal::NotGranted);
        }
        Self::Engine(refusal)
    }
}

impl From<KindRefusal> for Refusal {
    fn from(refusal: KindRefusal) -> Self {
        Self::Kind(refusal)
    }
}

impl From<FactRefusal> for Refusal {
    fn from(refusal: FactRefusal) -> Self {
        Self::Declaration(refusal)
    }
}

impl From<NodeRefusal> for Refusal {
    fn from(refusal: NodeRefusal) -> Self {
        Self::Node(refusal)
    }
}

impl From<Refused> for Refusal {
    fn from(refusal: Refused) -> Self {
        Self::Definitions(refusal)
    }
}

impl From<AddressRefused> for Refusal {
    fn from(refusal: AddressRefused) -> Self {
        Self::WebhookAddress(refusal)
    }
}

impl From<ServiceRefusal> for Refusal {
    fn from(refusal: ServiceRefusal) -> Self {
        Self::Service(refusal)
    }
}

impl From<RecordRefusal> for Refusal {
    fn from(refusal: RecordRefusal) -> Self {
        Self::Record(refusal)
    }
}
