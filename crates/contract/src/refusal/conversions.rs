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
    /// One arm for every case of the engine's refusal, so a case added there is a build error here until it is placed. A refusal of a
    /// unit the front has a case for takes that case; every other stays the engine's own, `Engine`. The case decides no status: each
    /// refusal is answered under its code's own class (`base::Code::class`), whichever case holds it.
    fn from(refusal: EngineRefusal) -> Self {
        match refusal {
            EngineRefusal::Unit(passed) => Self::Unit(passed),
            EngineRefusal::Trigger(passed) => Self::Trigger(passed),
            EngineRefusal::Record(passed) => Self::Record(passed),
            EngineRefusal::Declaration(passed) => Self::Declaration(passed),
            EngineRefusal::Node(passed) => Self::Node(passed),
            EngineRefusal::Body(passed) => Self::Body(passed),
            // A transaction that wrote no action, and a head the sealer has not written yet, are what the asker named: the front's own codes.
            EngineRefusal::TransactionWroteNoAction => Self::ActionUnknown,
            EngineRefusal::Seal(SealRefusal::HeadNotWritten) => Self::HeadUnknown,
            own @ (EngineRefusal::Transaction(_)
            | EngineRefusal::Seal(_)
            | EngineRefusal::Action(_)
            | EngineRefusal::Recorded(_)
            | EngineRefusal::Timed(_)
            | EngineRefusal::Kind(_)
            | EngineRefusal::Carry(_)
            | EngineRefusal::ConfigurationInvalid
            | EngineRefusal::ArgumentInvalid
            | EngineRefusal::UniqueViolation(_)
            | EngineRefusal::ForeignKeyViolation(_)
            | EngineRefusal::NotNullViolation(_)
            | EngineRefusal::CheckViolation(_)
            | EngineRefusal::DatabaseOther(_)
            | EngineRefusal::DatabaseNoState
            | EngineRefusal::SqlStateMalformed
            | EngineRefusal::Io
            | EngineRefusal::Tls
            | EngineRefusal::Protocol
            | EngineRefusal::RowNotFound
            | EngineRefusal::TypeNotFound
            | EngineRefusal::ColumnIndexOutOfBounds
            | EngineRefusal::ColumnNotFound
            | EngineRefusal::ColumnDecode
            | EngineRefusal::Encode
            | EngineRefusal::Decode
            | EngineRefusal::AnyDriver
            | EngineRefusal::PoolTimedOut
            | EngineRefusal::PoolClosed
            | EngineRefusal::WorkerCrashed
            | EngineRefusal::MigrationMismatch(_)
            | EngineRefusal::MigrationSource
            | EngineRefusal::MigrationMissing(_)
            | EngineRefusal::MigrationNotPresent(_)
            | EngineRefusal::MigrationTooOld(_)
            | EngineRefusal::MigrationTooNew(_)
            | EngineRefusal::MigrationBreaking(_)
            | EngineRefusal::MigrationVerdict(_)
            | EngineRefusal::MigrationDirty(_)
            | EngineRefusal::MigrationForceNotSupported
            | EngineRefusal::MigrationUnlisted
            | EngineRefusal::BeginFailed
            | EngineRefusal::SavePointInvalid
            | EngineRefusal::SqlxUnlisted
            | EngineRefusal::ValueNotBound
            | EngineRefusal::ValueOutOfRange
            | EngineRefusal::WriterClosed
            | EngineRefusal::AnswerLost
            | EngineRefusal::ReplayExhausted
            | EngineRefusal::FoundingNotApplied(_)
            | EngineRefusal::RowsUnreadable(_)
            | EngineRefusal::WriterStopped(_)
            | EngineRefusal::WallAlreadyOpen
            | EngineRefusal::WallNotOpen
            | EngineRefusal::StatementTooWide
            | EngineRefusal::WriterCrashed
            | EngineRefusal::UnwoundBatchCommitted
            | EngineRefusal::UnwoundBatchDropped
            | EngineRefusal::UnwoundBatchFlying
            | EngineRefusal::GroupKeyUnexpected
            | EngineRefusal::TimeUnread
            | EngineRefusal::PoolAllowsNoConnection
            | EngineRefusal::ActWithoutAction
            | EngineRefusal::ReplayOfUnproven
            | EngineRefusal::StoredVersionNumberDiffers
            | EngineRefusal::StoredTriggerGone
            | EngineRefusal::StoredRowUnowned
            | EngineRefusal::UnheardBeyondCount
            | EngineRefusal::WallKeyUnavailable
            | EngineRefusal::RowTagFailed
            | EngineRefusal::WallStopped
            | EngineRefusal::RowTagKeyUnusable
            | EngineRefusal::CarriedVersionAbsent
            | EngineRefusal::NoHeadAtDate
            | EngineRefusal::BusinessDateNotTime
            | EngineRefusal::NoBusinessDateMarked
            | EngineRefusal::TimerNotByHand
            | EngineRefusal::AttemptsBeyondCount
            | EngineRefusal::Undoing(_)
            | EngineRefusal::ChainNotIntact(_)
            | EngineRefusal::ValueKeyUnusable
            | EngineRefusal::ValueSealFailed
            | EngineRefusal::ValueErased
            | EngineRefusal::EraseNotGranted
            | EngineRefusal::EraseNotSensitive
            | EngineRefusal::ValueKeyConflict) => Self::Engine(own),
        }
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
