//! The cause a refused transaction holds (rule 1; founder-rulings.md#transaction, "yes. the system must show"): the refusal of the
//! unit it came from. The transaction atom takes its cause as a type parameter (`transaction::outcome::Cause`) and
//! names no unit's refusal; this enum names them all, the declarations' among them, so it is the engine's, the crate above
//! every unit whose refusal can refuse a transaction. Its codes and numbers are the refusals' own, and each is stored with its
//! pass path (`base::Passed`), so every stored leaf and every stored cause reads back as it was written, its table named by the
//! path and never searched for. The types of the transaction atom the engine holds are named here
//! once, over this cause.

use crate::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use crate::words::{Said, Words};
use crate::command::refusal::ReadRefusal;
use crate::grant::refusal::ScopeRefusal;
use crate::keys::refusal::EraseRefusal;
use crate::kind_rules::ending::refusal::EndRefusal;
use crate::kind_rules::refusal::Rule as KindRule;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use transaction::refusal::Refusal;
use trigger::refusal::Refusal as TriggerRefusal;
use base::refusal::Refusal as UnitRefusal;


/// The refusal a transaction was refused with, by the unit it came from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    /// The abstract unit's refusal.
    Unit(UnitRefusal),
    /// The trigger unit's own refusal.
    Trigger(TriggerRefusal),
    /// The transaction unit's own refusal.
    Transaction(Refusal),
    /// The record unit's own refusal.
    Record(RecordRefusal),
    /// A refusal of what a wall declares: JG056 to JG071, but for the codes of a unit's
    /// declared type, which left the core (founder-rulings.md#fact-and-unit).
    Declaration(DeclarationRefusal),
    /// A refusal of a fact declaration's limits, or of a fact against them: JG072 to JG084.
    Fact(FactRefusal),
    /// The node unit's own refusal: a membership change the roster or the wall refuses.
    Node(NodeRefusal),
    /// The wall's own refusal: a command touches a unit the wall holds out.
    Held(Held),
    /// A kind's rule the act breaks, or a kind version declared out of turn: JG1250 to JG1257 (`kind_rules`).
    Kind(KindRule),
    /// What the command read has moved on (docs/design.md section 2): JG1390.
    Read(ReadRefusal),
    /// The act goes beyond the scope of the grant it is decided under: JG1380 to JG1383.
    Scope(ScopeRefusal),
    /// The act's erasure is refused (ADR 0012 step 2): JG814.
    Erase(EraseRefusal),
    /// The act meets the end of a kind (design.md 4.7): JG1292, JG1297 to JG1299.
    Ended(EndRefusal),
}

/// A refusal the wall gives of a command whose trigger is proven: its units are held out (design.md section 11).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Held {
    /// The command touches a unit a failing row holds out: the unit is refused until it is restored; the rest of the wall writes.
    UnitHeldOut,
    /// The act reads a sensitive value of a unit or a node whose key the key service no longer holds: it was erased
    /// (founder-rulings.md#erasure, design.md section 10). The value cannot be opened, so a rule that needs it is never judged with
    /// the sealed bytes, a guess or nothing.
    ValueErased,
    /// The act reads a sensitive value that cannot be opened for another reason than erasure: its key is refused, its tag does not
    /// hold, it is no sealed value, or its plaintext is no value of the type its attribute declares.
    ValueUnreadable,
    /// The act touches a unit held out because the wall's store is behind the head anchored for it (design.md:162: "Store
    /// rolled back | Detected against the anchored head"): the unit is refused until the store is restored to the head.
    StoreRolledBack,
    /// The act touches a unit held out because the wall's sealed rows disagree with the anchored head, ahead of it or at its
    /// number with another head (design.md:161: "Tag or head mismatch"): the unit is refused until the store is restored to the
    /// head.
    TagOrHeadMismatch,
}

base::coded! {
    Held passes []
    UnitHeldOut = base::Code::UnitHeldOut,
    ValueErased = base::Code::HeldValueErased,
    ValueUnreadable = base::Code::ValueUnreadable,
    StoreRolledBack = base::Code::StoreRolledBack,
    TagOrHeadMismatch = base::Code::TagOrHeadMismatch,
}

impl Held {
    /// What the refusal says and the next step, beside its code, where it has words.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::ValueErased => Said::Own(Words::new("The sensitive value needed is sealed and its key was destroyed by erasure; the value cannot be opened.", "Change the act so it does not read the erased value.")),
            Self::UnitHeldOut | Self::ValueUnreadable | Self::StoreRolledBack | Self::TagOrHeadMismatch => Said::Unsaid,
        }
    }
}

impl Cause {
    /// What the cause says and the next step: the words of the refusal it holds, as the unit that owns its code writes them.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(refusal) => refusal.words(),
            Self::Trigger(refusal) => refusal.words(),
            Self::Transaction(refusal) => refusal.words(),
            Self::Record(refusal) => refusal.words(),
            Self::Declaration(refusal) => refusal.words(),
            Self::Fact(refusal) => refusal.words(),
            Self::Node(refusal) => refusal.words(),
            Self::Held(refusal) => refusal.words(),
            Self::Kind(refusal) => refusal.words(),
            Self::Read(refusal) => refusal.words(),
            Self::Scope(refusal) => refusal.words(),
            Self::Erase(refusal) => refusal.words(),
            Self::Ended(refusal) => refusal.words(),
        }
    }

    /// The cause's code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unit(refusal) => refusal.code(),
            Self::Trigger(refusal) => refusal.code(),
            Self::Transaction(refusal) => refusal.code(),
            Self::Record(refusal) => refusal.code(),
            Self::Declaration(refusal) => refusal.code(),
            Self::Fact(refusal) => refusal.code(),
            Self::Node(refusal) => refusal.code(),
            Self::Held(refusal) => refusal.code(),
            Self::Kind(refusal) => refusal.code(),
            Self::Read(refusal) => refusal.code(),
            Self::Scope(refusal) => refusal.code(),
            Self::Erase(refusal) => refusal.code(),
            Self::Ended(refusal) => refusal.code(),
        }
    }

    /// The cause's class: its code's own, as the table of codes names it.
    #[must_use]
    pub const fn class(&self) -> base::RefusalClass {
        match self {
            Self::Unit(refusal) => refusal.class(),
            Self::Trigger(refusal) => refusal.class(),
            Self::Transaction(refusal) => refusal.class(),
            Self::Record(refusal) => refusal.class(),
            Self::Declaration(refusal) => refusal.class(),
            Self::Fact(refusal) => refusal.class(),
            Self::Node(refusal) => refusal.class(),
            Self::Held(refusal) => refusal.class(),
            Self::Kind(refusal) => refusal.class(),
            Self::Read(refusal) => refusal.class(),
            Self::Scope(refusal) => refusal.class(),
            Self::Erase(refusal) => refusal.class(),
            Self::Ended(refusal) => refusal.class(),
        }
    }

    /// The cause's number, as the store holds it: the number of the refusal it holds, read from that refusal's own `coded!`
    /// table at compile time.
    #[must_use]
    pub const fn number(&self) -> i64 {
        match self {
            Self::Unit(refusal) => refusal.number(),
            Self::Trigger(refusal) => refusal.number(),
            Self::Transaction(refusal) => refusal.number(),
            Self::Record(refusal) => refusal.number(),
            Self::Declaration(refusal) => refusal.number(),
            Self::Fact(refusal) => refusal.number(),
            Self::Node(refusal) => refusal.number(),
            Self::Held(refusal) => refusal.number(),
            Self::Kind(refusal) => refusal.number(),
            Self::Read(refusal) => refusal.number(),
            Self::Scope(refusal) => refusal.number(),
            Self::Erase(refusal) => refusal.number(),
            Self::Ended(refusal) => refusal.number(),
        }
    }

    /// The cause of a refusal of the declarations, a fact's limits included: one path from the outer enum, `FactRefusal`,
    /// which passes a refusal of the declarations up whole. A refusal passed up from a unit below is that unit's cause, so a
    /// cause is always the unit that owns its code. A caller holding a refusal of the declarations hands it in with `into`.
    #[must_use]
    pub const fn of_declaration(refusal: FactRefusal) -> Self {
        match refusal {
            FactRefusal::Declaration(DeclarationRefusal::Unit(passed)) => Self::Unit(passed),
            FactRefusal::Declaration(DeclarationRefusal::Record(passed)) => Self::of_record(passed),
            FactRefusal::Declaration(
                own @ (DeclarationRefusal::AttributeNotDeclared
                | DeclarationRefusal::DeclarationInUse
                | DeclarationRefusal::DeclarationUnknown
                | DeclarationRefusal::AttributeAlreadyDeclared
                | DeclarationRefusal::ValueTypeMismatch
                | DeclarationRefusal::DeclarationEnded
                | DeclarationRefusal::MeasureNotDeclared
                | DeclarationRefusal::MeasureDeclarationInUse
                | DeclarationRefusal::MeasureAlreadyDeclared),
            ) => Self::Declaration(own),
            FactRefusal::LimitsMissing
            | FactRefusal::LimitsReversed
            | FactRefusal::LimitOutOfType
            | FactRefusal::LimitNotOfType
            | FactRefusal::ChoiceOutsideLimits
            | FactRefusal::ChoiceRepeated
            | FactRefusal::FactOutsideFormat
            | FactRefusal::FactTooShort
            | FactRefusal::FactTooLong
            | FactRefusal::FactBelowRange
            | FactRefusal::FactAboveRange
            | FactRefusal::FactNotAllowed
            | FactRefusal::FactScaleWrong => Self::Fact(refusal),
        }
    }

    /// The cause of a refusal of the transaction unit: a refusal it passes up from a unit below is that unit's cause, so
    /// a cause is always the unit that owns its code.
    #[must_use]
    pub const fn of_transaction(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Unit(passed) => Self::Unit(passed),
            Refusal::Record(passed) => Self::of_record(passed),
            Refusal::ReasonBlank
            | Refusal::RefusedMovesValue
            | Refusal::LineOutOfOrder
            | Refusal::TriggerDisagrees
            | Refusal::LeafMismatch
            | Refusal::PathUnitUnknown
            | Refusal::ChangesNothing
            | Refusal::CauseNumberUnknown
            | Refusal::FactAttributeRepeated
            | Refusal::PathsOverCeiling
            | Refusal::FactsOverCeiling
            | Refusal::MembershipsOverCeiling
            | Refusal::StartsOverCeiling => Self::Transaction(refusal),
        }
    }

    /// The cause of a refusal of the node unit: a refusal it passes up from a unit below is that unit's cause.
    #[must_use]
    pub const fn of_node(refusal: NodeRefusal) -> Self {
        match refusal {
            NodeRefusal::Unit(passed) => Self::Unit(passed),
            NodeRefusal::Record(passed) => Self::of_record(passed),
            NodeRefusal::FactAttributeRepeated
            | NodeRefusal::FactTagUnknown
            | NodeRefusal::NodeLeafMismatch
            | NodeRefusal::FactOfAnotherNode
            | NodeRefusal::VersionOfAnotherNode
            | NodeRefusal::VersionWithoutChange
            | NodeRefusal::FactRetractedAtStart
            | NodeRefusal::VersionOfAnotherWall
            | NodeRefusal::ChangeRepeated
            | NodeRefusal::ChangeLineOutOfOrder
            | NodeRefusal::ChangeLineOverflow
            | NodeRefusal::ChangeOfAnotherTransaction
            | NodeRefusal::ChangeLeafMismatch
            | NodeRefusal::MemberColumnsNotOne
            | NodeRefusal::AlreadyMember
            | NodeRefusal::NotMember
            | NodeRefusal::MembershipOfAnotherWall
            | NodeRefusal::NodeUnknown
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
            | NodeRefusal::OperationNotInRole => Self::Node(refusal),
        }
    }

    /// The cause of a refusal of the record unit: its passed-up abstract refusal is the abstract unit's cause.
    #[must_use]
    pub const fn of_record(refusal: RecordRefusal) -> Self {
        match refusal {
            RecordRefusal::Unit(passed) => Self::Unit(passed),
            RecordRefusal::AmountOverflow
            | RecordRefusal::LineBelowOne
            | RecordRefusal::LineOverflow
            | RecordRefusal::CountOverflow
            | RecordRefusal::VersionBelowOne
            | RecordRefusal::VersionOverflow
            | RecordRefusal::VersionOfAnotherUnit
            | RecordRefusal::VersionWithoutChange
            | RecordRefusal::HoldingBelowZero
            | RecordRefusal::HoldingAboveZero
            | RecordRefusal::StartWithoutFact
            | RecordRefusal::RowForeign
            | RecordRefusal::UnitUnknown
            | RecordRefusal::UnitAlreadyStarted
            | RecordRefusal::VersionNotOfItsChain
            | RecordRefusal::UnitNotYours
            | RecordRefusal::StanceUnknown
            | RecordRefusal::PermitUnknown
            | RecordRefusal::ModHalfStored
            | RecordRefusal::FactAttributeRepeated
            | RecordRefusal::ModdingUnknown => Self::Record(refusal),
        }
    }
}

// The cause's pass path (`base::Passed`): the step number of the unit it holds the refusal of, then that refusal's own
// path, so a stored cause reads back from its path and number by one match per step. Every cause holds a unit's refusal, so
// its path is never empty: the empty path is refused.
base::passed! {
    Cause passes [Unit = 1, Trigger = 2, Transaction = 3, Record = 4, Declaration = 5, Fact = 6, Node = 7, Held = 8, Kind = 9, Read = 10, Scope = 11, Erase = 12, Ended = 13]
    carries []
    own []
}

/// A refusal of the node unit as its cause (`of_node`): what a request decided after its facts' check gives up
/// (`node::link::Asked::admit`).
impl From<NodeRefusal> for Cause {
    fn from(refusal: NodeRefusal) -> Self {
        Self::of_node(refusal)
    }
}

impl transaction::outcome::Cause for Cause {
    fn code(&self) -> &'static str {
        Self::code(self)
    }

    fn number(&self) -> i64 {
        Self::number(self)
    }
}
