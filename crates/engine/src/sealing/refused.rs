//! Decides whether a unit's refusal of a stored row is a row that differs.

use super::recomputed::Recomputed;
use crate::refusal::Refusal;
use action::refusal::Refusal as ActionRefusal;
use node::refusal::Refusal as NodeRefusal;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::refusal::Refusal as TriggerRefusal;

impl Recomputed {
    /// A unit's refusal of a stored row. Its own check that the row states another leaf than its fields give (JG412, JG509,
    /// JG1003, JG1014, JG1102) is a row that differs, which the seal names changed; any other refusal stands as the row's.
    pub(super) fn refused(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Trigger(refused) => Self::of_trigger(refused),
            Refusal::Transaction(refused) => Self::of_transaction(refused),
            Refusal::Action(refused) => Self::of_action(refused),
            Refusal::Node(refused) => Self::of_node(refused),
            Refusal::Unit(..)
            | Refusal::Record(..)
            | Refusal::Seal(..)
            | Refusal::Declaration(..)
            | Refusal::Recorded(..)
            | Refusal::Timed(..)
            | Refusal::Kind(..)
            | Refusal::Carry(..)
            | Refusal::Body(..)
            | Refusal::ConfigurationInvalid
            | Refusal::ArgumentInvalid
            | Refusal::UniqueViolation(..)
            | Refusal::ForeignKeyViolation(..)
            | Refusal::NotNullViolation(..)
            | Refusal::CheckViolation(..)
            | Refusal::DatabaseOther(..)
            | Refusal::DatabaseNoState
            | Refusal::SqlStateMalformed
            | Refusal::Io
            | Refusal::Tls
            | Refusal::Protocol
            | Refusal::RowNotFound
            | Refusal::TypeNotFound
            | Refusal::ColumnIndexOutOfBounds
            | Refusal::ColumnNotFound
            | Refusal::ColumnDecode
            | Refusal::Encode
            | Refusal::Decode
            | Refusal::AnyDriver
            | Refusal::PoolTimedOut
            | Refusal::PoolClosed
            | Refusal::WorkerCrashed
            | Refusal::MigrationMismatch(..)
            | Refusal::MigrationSource
            | Refusal::MigrationMissing(..)
            | Refusal::MigrationNotPresent(..)
            | Refusal::MigrationTooOld(..)
            | Refusal::MigrationTooNew(..)
            | Refusal::MigrationBreaking(..)
            | Refusal::MigrationVerdict(..)
            | Refusal::MigrationDirty(..)
            | Refusal::MigrationForceNotSupported
            | Refusal::MigrationUnlisted
            | Refusal::BeginFailed
            | Refusal::SavePointInvalid
            | Refusal::SqlxUnlisted
            | Refusal::ValueNotBound
            | Refusal::ValueOutOfRange
            | Refusal::WriterClosed
            | Refusal::AnswerLost
            | Refusal::ReplayExhausted
            | Refusal::FoundingNotApplied(..)
            | Refusal::RowsUnreadable(..)
            | Refusal::WriterStopped(..)
            | Refusal::WallAlreadyOpen
            | Refusal::WallNotOpen
            | Refusal::StatementTooWide
            | Refusal::WriterCrashed
            | Refusal::UnwoundBatchCommitted
            | Refusal::UnwoundBatchDropped
            | Refusal::UnwoundBatchFlying
            | Refusal::GroupKeyUnexpected
            | Refusal::TimeUnread
            | Refusal::PoolAllowsNoConnection
            | Refusal::ActWithoutAction
            | Refusal::ReplayOfUnproven
            | Refusal::StoredVersionNumberDiffers
            | Refusal::StoredTriggerGone
            | Refusal::StoredRowUnowned
            | Refusal::UnheardBeyondCount
            | Refusal::WallKeyUnavailable
            | Refusal::RowTagFailed
            | Refusal::WallStopped
            | Refusal::RowTagKeyUnusable
            | Refusal::CarriedVersionAbsent
            | Refusal::TimerNotByHand
            | Refusal::AttemptsBeyondCount
            | Refusal::TransactionWroteNoAction
            | Refusal::Undoing(..)
            | Refusal::ChainNotIntact(..)
            | Refusal::ValueKeyUnusable
            | Refusal::ValueSealFailed
            | Refusal::ValueErased
            | Refusal::EraseNotGranted
            | Refusal::EraseNotSensitive
            | Refusal::ValueKeyConflict
            | Refusal::NoHeadAtDate
            | Refusal::BusinessDateNotTime
            | Refusal::NoBusinessDateMarked => Self::Refused(refusal),
        }
    }

    /// The trigger atom's refusal of a stored row.
    fn of_trigger(refusal: TriggerRefusal) -> Self {
        match refusal {
            TriggerRefusal::LeafMismatch => Self::Differs,
            TriggerRefusal::Unit(..)
            | TriggerRefusal::Record(..)
            | TriggerRefusal::CustomKeyLength
            | TriggerRefusal::CustomKeyBlank
            | TriggerRefusal::SecretNotThirtyTwoBytes
            | TriggerRefusal::PublicKeyInvalid
            | TriggerRefusal::KeyEndsBeforeStart
            | TriggerRefusal::KeyUnknown
            | TriggerRefusal::KeyIdAmbiguous
            | TriggerRefusal::KeyOfAnotherOrigin
            | TriggerRefusal::KeyNotYetValid
            | TriggerRefusal::KeyEnded
            | TriggerRefusal::ProofNotSixtyFourBytes
            | TriggerRefusal::ProofDoesNotMatch
            | TriggerRefusal::CustomKeyUsedForAnotherAsk
            | TriggerRefusal::ValueAskWithoutCustomKey
            | TriggerRefusal::FactAttributeRepeated
            | TriggerRefusal::ClaimOfAnotherWall
            | TriggerRefusal::CommandHashMismatch
            | TriggerRefusal::AgentOfAnotherKey
            | TriggerRefusal::ActionNotOperation
            | TriggerRefusal::TriggerUsedForAnotherAsk
            | TriggerRefusal::KeyOfAnotherWall
            | TriggerRefusal::SourceNotOne
            | TriggerRefusal::NotSigned
            | TriggerRefusal::SourceCaseUnknown
            | TriggerRefusal::CausedOriginNotWall
            | TriggerRefusal::CustomUnknown
            | TriggerRefusal::CauseSigned
            | TriggerRefusal::SentSourceCaseUnknown
            | TriggerRefusal::SentCustomUnknown
            | TriggerRefusal::SentCauseSigned
            | TriggerRefusal::KeyAgentNotStarted
            | TriggerRefusal::AdministrationStartedAgain
            | TriggerRefusal::AdministrationKeyWhileOthersStand
            | TriggerRefusal::KeyNameMissing
            | TriggerRefusal::KeyReasonMissing
            | TriggerRefusal::KeyTagMissing
            | TriggerRefusal::KeyRoleMissing
            | TriggerRefusal::KeyEraseRoleAlone
            | TriggerRefusal::KeyMetaTooLong
            | TriggerRefusal::KeyMetaIncomplete
            | TriggerRefusal::KeyPublicKeyHeld
            | TriggerRefusal::OperationClaimed
            | TriggerRefusal::OperationClaimUnknown
            | TriggerRefusal::OperationReconciled
            | TriggerRefusal::OperationStateRefused => Self::Refused(Refusal::Trigger(refusal)),
        }
    }

    /// The transaction atom's refusal of a stored row.
    fn of_transaction(refusal: TransactionRefusal) -> Self {
        match refusal {
            TransactionRefusal::LeafMismatch => Self::Differs,
            TransactionRefusal::Unit(..)
            | TransactionRefusal::Record(..)
            | TransactionRefusal::ReasonBlank
            | TransactionRefusal::RefusedMovesValue
            | TransactionRefusal::LineOutOfOrder
            | TransactionRefusal::TriggerDisagrees
            | TransactionRefusal::PathUnitUnknown
            | TransactionRefusal::ChangesNothing
            | TransactionRefusal::CauseNumberUnknown
            | TransactionRefusal::FactAttributeRepeated
            | TransactionRefusal::PathsOverCeiling
            | TransactionRefusal::FactsOverCeiling
            | TransactionRefusal::MembershipsOverCeiling
            | TransactionRefusal::StartsOverCeiling => Self::Refused(Refusal::Transaction(refusal)),
        }
    }

    /// The action atom's refusal of a stored row.
    fn of_action(refusal: ActionRefusal) -> Self {
        match refusal {
            ActionRefusal::ActionLeafMismatch => Self::Differs,
            ActionRefusal::Unit(..)
            | ActionRefusal::Node(..)
            | ActionRefusal::Transaction(..)
            | ActionRefusal::Trigger(..)
            | ActionRefusal::Record(..)
            | ActionRefusal::RefusedActReaches
            | ActionRefusal::OperationUnknown
            | ActionRefusal::SentOperationUnknown
            | ActionRefusal::LevelUnknown
            | ActionRefusal::AppliedWithoutGrant
            | ActionRefusal::VersionOfAnotherWall
            | ActionRefusal::VersionOfAnotherTransaction
            | ActionRefusal::FactAttributeRepeated
            | ActionRefusal::CalledTwoWays
            | ActionRefusal::CalledOperationsMalformed
            | ActionRefusal::UsedMalformed => Self::Refused(Refusal::Action(refusal)),
        }
    }

    /// The node atom's refusal of a stored row.
    fn of_node(refusal: NodeRefusal) -> Self {
        match refusal {
            NodeRefusal::NodeLeafMismatch | NodeRefusal::ChangeLeafMismatch => Self::Differs,
            NodeRefusal::Unit(..)
            | NodeRefusal::Record(..)
            | NodeRefusal::FactAttributeRepeated
            | NodeRefusal::FactTagUnknown
            | NodeRefusal::FactOfAnotherNode
            | NodeRefusal::VersionOfAnotherNode
            | NodeRefusal::VersionWithoutChange
            | NodeRefusal::FactRetractedAtStart
            | NodeRefusal::VersionOfAnotherWall
            | NodeRefusal::ChangeRepeated
            | NodeRefusal::ChangeLineOutOfOrder
            | NodeRefusal::ChangeLineOverflow
            | NodeRefusal::ChangeOfAnotherTransaction
            | NodeRefusal::MemberColumnsNotOne
            | NodeRefusal::AlreadyMember
            | NodeRefusal::NotMember
            | NodeRefusal::MembershipOfAnotherWall
            | NodeRefusal::NodeUnknown
            | NodeRefusal::MemberUnknown
            | NodeRefusal::ActNodeTakesNoRequest
            | NodeRefusal::MembershipsOutOfStep
            | NodeRefusal::WalkTooDeep
            | NodeRefusal::CountOverflow
            | NodeRefusal::OperationNotOne
            | NodeRefusal::NotGranted
            | NodeRefusal::FoundingOnUsedWall
            | NodeRefusal::NodeLoop
            | NodeRefusal::GrantGivenNotHeld
            | NodeRefusal::GrantCreatedNotHeld
            | NodeRefusal::NodeIdHeld
            | NodeRefusal::NodeIdNotIssued
            | NodeRefusal::NodeNotYours
            | NodeRefusal::AtomUnknown
            | NodeRefusal::StepUnknown
            | NodeRefusal::AskUnknown
            | NodeRefusal::DecisionUnknown
            | NodeRefusal::BeginningWithoutMember
            | NodeRefusal::SentAtomUnknown
            | NodeRefusal::SentStepUnknown
            | NodeRefusal::SentAskUnknown
            | NodeRefusal::SentDecisionUnknown
            | NodeRefusal::SentBeginningWithoutMember
            | NodeRefusal::OperationNotInRole => Self::Refused(Refusal::Node(refusal)),
        }
    }
}
