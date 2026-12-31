//! Every refusal the trigger unit gives: one variant and one code per cause (JG400 to JG499), and the abstract unit's
//! refusal passed up as it is, with its own code. A refusal is a value, never a panic and never a string
//! (founder-rulings.md#no-sql-and-strict-code).

use base::refusal::Refusal as UnitRefusal;
use record::refusal::Refusal as RecordRefusal;
use base::words::{Said, Words};

/// Why the trigger unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused: an id, a time, a leaf, or a stored fact's type number, width, flag, text or amount.
    Unit(UnitRefusal),
    /// The record unit refused: the kind a trigger is realized under (`record::start::Under`), its name or its version.
    Record(RecordRefusal),
    /// A custom key is empty or longer than 255 bytes.
    CustomKeyLength,
    /// No character of a custom key shows (`base::blank`).
    CustomKeyBlank,
    /// A private key's secret is not 32 bytes.
    SecretNotThirtyTwoBytes,
    /// A public key is not 32 bytes or is not a point of the curve.
    PublicKeyInvalid,
    /// A key ends at or before its start.
    KeyEndsBeforeStart,
    /// The proof names a key that is not among the keys given.
    KeyUnknown,
    /// Two of the keys given hold the id the proof names.
    KeyIdAmbiguous,
    /// The key the proof names, or the key that signs, belongs to another origin than the trigger's.
    KeyOfAnotherOrigin,
    /// The key the proof names starts after the time of the check.
    KeyNotYetValid,
    /// The key the proof names ended at or before the time of the check.
    KeyEnded,
    /// A proof is not 64 bytes.
    ProofNotSixtyFourBytes,
    /// The proof is not the proof of these fields under that key.
    ProofDoesNotMatch,
    /// A stored trigger's leaf is not the leaf of its fields.
    LeafMismatch,
    /// The custom key is already used by another ask: it stays used for the ask it first came with, a refusal of that
    /// first ask included (founder-rulings.md#transaction, 2026-11-11, answer 4).
    CustomKeyUsedForAnotherAsk,
    /// An ask that moves value carries no custom key (founder-rulings.md#transaction, 2026-11-11, answer 4).
    ValueAskWithoutCustomKey,
    /// A trigger states two facts of one attribute: a trigger holds one value per attribute.
    FactAttributeRepeated,
    /// A proven claim names another wall than the writer's that proves it: the wall is a field of the signed claim, so the
    /// trigger is proven for the wall it is written in (founder-rulings.md#identity-agent-permission, rule 14).
    ClaimOfAnotherWall,
    /// The hash a trigger's origin signed is not the hash of the command the writer was asked to run: the origin signed one
    /// command and another is carried (design.md E1 and section 6, step 1; founder-rulings.md#trigger-and-action, "B is ok.").
    CommandHashMismatch,
    /// The claim names another agent than the one its key belongs to: an origin's key acts for its own agent only (design.md
    /// E1; founder-rulings.md#trigger-and-action).
    AgentOfAnotherKey,
    /// The action the claim names is not the action of the operation the command calls (design.md E1;
    /// founder-rulings.md#trigger-and-action).
    ActionNotOperation,
    /// The trigger's id already names an act or a repeat of another ask: one trigger id names one act or one repeat, and a
    /// different command under the same trigger is refused (founder-rulings.md#trigger-and-action, "B is ok."). A trigger is
    /// written once, so the refusal writes nothing.
    TriggerUsedForAnotherAsk,
    /// A key row or a key's end row folded into a wall's keys is of another wall.
    KeyOfAnotherWall,
    /// A stored trigger row holds a proof and a cause, or neither, or a cause by both a time and an act or by neither: a trigger's
    /// source is one case (the table's check refuses such a row at the insert).
    SourceNotOne,
    /// A trigger started by a kind has no proof to give: it is not signed by any key.
    NotSigned,
    /// A stored or recorded source case number names no case.
    SourceCaseUnknown,
    /// A stored trigger caused by a kind names an origin that is not its wall: a caused trigger's origin is its wall (`Claim::started`).
    CausedOriginNotWall,
    /// A stored custom key case number names no case: a claim carries no custom key or one.
    CustomUnknown,
    /// A stored cause names the signed source case: a cause is by a time or an act, and a signed trigger has no cause.
    CauseSigned,
    /// A source case number a caller sent names no case.
    SentSourceCaseUnknown,
    /// A custom key case number a caller sent names no case: a claim carries no custom key or one.
    SentCustomUnknown,
    /// A cause a caller sent names the signed source case: a cause is by a time or an act.
    SentCauseSigned,
    /// A key begun for an agent that is no started Agent unit of the wall: a key signs as its agent, so its agent is an actor the
    /// wall started under the generic Agent kind (ADR 0009: "Every later agent starts on the same wall by an act that starts an Agent
    /// unit under the generic Agent kind with its origin, its public key and its grants"; docs/defects.md row 138).
    KeyAgentNotStarted,
    /// An act starts a platform administration agent on a wall that started one already: a wall holds one (ADR 0017; founder,
    /// 2026-12-21: "then C").
    AdministrationStartedAgain,
    /// The wall's platform administration agent begins a key while a key of another agent of the wall stands: it begins keys only on
    /// a closed wall, whose every other key ended (ADR 0011:12, ADR 0017:31).
    AdministrationKeyWhileOthersStand,
    /// A key's name is missing or blank.
    KeyNameMissing,
    /// A key's reason is missing or blank.
    KeyReasonMissing,
    /// A key's tag is missing or blank.
    KeyTagMissing,
    /// A key's role is missing or blank.
    KeyRoleMissing,
    /// A key is made for the erase role alone: a read-write key holds Erase.
    KeyEraseRoleAlone,
    /// A key's name, reason, tag or role is longer than 255 bytes.
    KeyMetaTooLong,
    /// A stored key row carries only part of its metadata.
    KeyMetaIncomplete,
    /// A key's public bytes belong to a key of another agent already: one key never signs for two agents.
    KeyPublicKeyHeld,
    /// An operation key's claim is still held and has no recorded outcome yet: the ask is not run a second time while the claim stands.
    OperationClaimed,
    /// The claim under an operation key passed its expiry with no recorded outcome, so the engine marks the operation unknown and
    /// does not run the ask again until its owner reconciles it.
    OperationClaimUnknown,
    /// The operation key was reconciled after an unknown claim and is closed: the next act takes a new operation key and the old
    /// key is never run again.
    OperationReconciled,
    /// The operation record refuses that step from its state: the operation state model allows only its named transitions.
    OperationStateRefused,
}

base::coded! {
    Refusal passes [Unit = 1, Record = 2]
    CustomKeyLength = base::Code::CustomKeyLength,
    CustomKeyBlank = base::Code::CustomKeyBlank,
    SecretNotThirtyTwoBytes = base::Code::SecretNotThirtyTwoBytes,
    PublicKeyInvalid = base::Code::PublicKeyInvalid,
    KeyEndsBeforeStart = base::Code::KeyEndsBeforeStart,
    KeyUnknown = base::Code::KeyUnknown,
    KeyIdAmbiguous = base::Code::KeyIdAmbiguous,
    KeyOfAnotherOrigin = base::Code::KeyOfAnotherOrigin,
    KeyNotYetValid = base::Code::KeyNotYetValid,
    KeyEnded = base::Code::KeyEnded,
    ProofNotSixtyFourBytes = base::Code::ProofNotSixtyFourBytes,
    ProofDoesNotMatch = base::Code::ProofDoesNotMatch,
    LeafMismatch = base::Code::TriggerLeafMismatch,
    CustomKeyUsedForAnotherAsk = base::Code::CustomKeyUsedForAnotherAsk,
    ValueAskWithoutCustomKey = base::Code::ValueAskWithoutCustomKey,
    FactAttributeRepeated = base::Code::TriggerFactAttributeRepeated,
    ClaimOfAnotherWall = base::Code::ClaimOfAnotherWall,
    CommandHashMismatch = base::Code::CommandHashMismatch,
    AgentOfAnotherKey = base::Code::AgentOfAnotherKey,
    ActionNotOperation = base::Code::ActionNotOperation,
    TriggerUsedForAnotherAsk = base::Code::TriggerUsedForAnotherAsk,
    KeyOfAnotherWall = base::Code::KeyOfAnotherWall,
    SourceNotOne = base::Code::SourceNotOne,
    NotSigned = base::Code::NotSigned,
    SourceCaseUnknown = base::Code::SourceCaseUnknown,
    CausedOriginNotWall = base::Code::CausedOriginNotWall,
    CustomUnknown = base::Code::CustomUnknown,
    CauseSigned = base::Code::CauseSigned,
    SentSourceCaseUnknown = base::Code::SentSourceCaseUnknown,
    SentCustomUnknown = base::Code::SentCustomUnknown,
    SentCauseSigned = base::Code::SentCauseSigned,
    KeyAgentNotStarted = base::Code::KeyAgentNotStarted,
    AdministrationStartedAgain = base::Code::AdministrationStartedAgain,
    AdministrationKeyWhileOthersStand = base::Code::AdministrationKeyWhileOthersStand,
    KeyNameMissing = base::Code::KeyNameMissing,
    KeyReasonMissing = base::Code::KeyReasonMissing,
    KeyTagMissing = base::Code::KeyTagMissing,
    KeyRoleMissing = base::Code::KeyRoleMissing,
    KeyEraseRoleAlone = base::Code::KeyEraseRoleAlone,
    KeyMetaTooLong = base::Code::KeyMetaTooLong,
    KeyMetaIncomplete = base::Code::KeyMetaIncomplete,
    KeyPublicKeyHeld = base::Code::KeyPublicKeyHeld,
    OperationClaimed = base::Code::OperationClaimed,
    OperationClaimUnknown = base::Code::OperationClaimUnknown,
    OperationReconciled = base::Code::OperationReconciled,
    OperationStateRefused = base::Code::OperationStateRefused,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::Record(passed) => passed.words(),
            Self::CustomKeyLength => Said::Own(Words::new("The custom key is empty or longer than 255 bytes.", "Send a custom key from 1 to 255 bytes.")),
            Self::CustomKeyBlank => Said::Own(Words::new("The custom key has no visible character.", "Send a custom key with at least one visible character.")),
            Self::SecretNotThirtyTwoBytes => Said::Own(Words::new("A private key's secret is not 32 bytes.", "Send a secret of 32 bytes.")),
            Self::PublicKeyInvalid => Said::Own(Words::new("A public key is not 32 bytes or is not a valid point on the curve.", "Send a valid 32-byte public key.")),
            Self::KeyEndsBeforeStart => Said::Own(Words::new("A key ends at or before its start.", "Set the key's end after its start.")),
            Self::KeyUnknown => Said::Own(Words::new("The proof names a key that is not among the keys given.", "Send the proof under a key the record holds.")),
            Self::KeyIdAmbiguous => Said::Own(Words::new("Two keys given hold the id the proof names.", "Use distinct key ids.")),
            Self::KeyOfAnotherOrigin => Said::Own(Words::new("The key named or signing belongs to another origin than the trigger's.", "Sign with a key of the trigger's origin.")),
            Self::KeyNotYetValid => Said::Own(Words::new("The key starts after the time of the check.", "Wait until the key starts, or use a key that has started.")),
            Self::KeyEnded => Said::Own(Words::new("The key ended at or before the time of the check.", "Use a key that has not ended.")),
            Self::ProofNotSixtyFourBytes => Said::Own(Words::new("A proof is not 64 bytes.", "Send the proof as 64 bytes.")),
            Self::ProofDoesNotMatch => Said::Own(Words::new("The proof is not the proof of these fields under that key.", "Sign the exact fields again with the key's private half.")),
            Self::LeafMismatch => Said::Own(Words::new("A stored trigger does not match its fields.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CustomKeyUsedForAnotherAsk => Said::Own(Words::new("The custom key already belongs to another ask.", "Use a new custom key for this ask.")),
            Self::ValueAskWithoutCustomKey => Said::Own(Words::new("An ask that moves value carries no custom key.", "Send a custom key with an ask that moves value.")),
            Self::FactAttributeRepeated => Said::Own(Words::new("A trigger states two facts of one attribute.", "State one value per attribute in a trigger.")),
            Self::ClaimOfAnotherWall => Said::Own(Words::new("The signed claim names an organization other than the one it is proven in.", "Sign the claim for the organization the trigger is written in.")),
            Self::CommandHashMismatch => Said::Own(Words::new("The signed command hash is not the hash of the command sent.", "Sign the exact command sent and send that command.")),
            Self::AgentOfAnotherKey => Said::Own(Words::new("The claim names another agent than the one its key belongs to.", "Name the agent the signing key belongs to, or sign with that agent's key.")),
            Self::ActionNotOperation => Said::Own(Words::new("The action the claim names is not the action of the operation the command calls.", "Send the action for the operation the command calls.")),
            Self::TriggerUsedForAnotherAsk => Said::Own(Words::new("The trigger's id already belongs to another ask or act.", "Use a new trigger id for this ask.")),
            Self::KeyOfAnotherWall => Said::Own(Words::new("A key or key end folded into this organization's keys belongs to another organization.", "Use keys of this organization only.")),
            Self::SourceNotOne => Said::Own(Words::new("A stored trigger's source is not one case: it has a proof and a cause, neither, or two causes.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::NotSigned => Said::Own(Words::new("A trigger started by a kind has no proof to show; no key signed it.", "Use its trigger kind's cause instead of a proof.")),
            Self::SourceCaseUnknown => Said::Own(Words::new("A stored or recorded source case number names no case.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CausedOriginNotWall => Said::Own(Words::new("A stored trigger caused by a kind names an origin that is not its organization.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CustomUnknown => Said::Own(Words::new("A stored custom key case number names no case.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::SentSourceCaseUnknown => Said::Own(Words::new("The cause sent carries a source case number that names no case.", "Send 2 for a time, 3 for an act, 4 for a time on a node or 5 for an act on a unit.")),
            Self::SentCustomUnknown => Said::Own(Words::new("The claim sent carries a custom key case number that names no case.", "Send 1 for a claim with no custom key or 2 and the key's text for one that has it.")),
            Self::SentCauseSigned => Said::Own(Words::new("The cause sent names the signed source case; a signed trigger has no cause.", "Send the signed trigger as its claim and its proof, with no cause.")),
            Self::CauseSigned => Said::Own(Words::new("A stored cause names the signed source case; a signed trigger has no cause.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::KeyAgentNotStarted => Said::Own(Words::new("The key names an agent the organization never started as an Agent unit.", "Start the agent under an Agent kind first, then begin its key.")),
            Self::AdministrationStartedAgain => Said::Own(Words::new("The organization's wall started its platform administration agent already.", "Act as the administration agent the wall holds.")),
            Self::AdministrationKeyWhileOthersStand => Said::Own(Words::new("The platform administration agent begins a key while another agent's key of the wall stands.", "Begin the key with a standing key of the wall, or restore the product only after its delete.")),
            Self::KeyNameMissing => Said::Own(Words::new("The key has no name.", "Name the key's actor: a non-blank name of at most 255 bytes.")),
            Self::KeyReasonMissing => Said::Own(Words::new("The key has no reason.", "State why the key is made: a non-blank reason of at most 255 bytes.")),
            Self::KeyTagMissing => Said::Own(Words::new("The key has no tag.", "Give the key a tag: person, agent, background work, service, or a tag of your own.")),
            Self::KeyRoleMissing => Said::Own(Words::new("The key has no role.", "Give the key a role: read, write, read-write, deploy, admin, or a role of your own.")),
            Self::KeyEraseRoleAlone => Said::Own(Words::new("A key is made for the erase role alone.", "Give the key the read-write role, which holds Erase, beside the operations its actor needs.")),
            Self::KeyMetaTooLong => Said::Own(Words::new("A key's name, reason, tag or role is longer than 255 bytes.", "Shorten it to at most 255 bytes.")),
            Self::KeyMetaIncomplete => Said::Own(Words::new("A key row carries only part of its metadata.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::KeyPublicKeyHeld => Said::Own(Words::new("The key's public bytes belong to a key of another agent already.", "Make the actor a key of its own; one key never signs for two agents.")),
            Self::OperationClaimed => Said::Own(Words::new("An operation key's claim is still held and has no recorded outcome yet.", "Wait for the first ask's answer or retry with the same operation key after it.")),
            Self::OperationClaimUnknown => Said::Own(Words::new("The operation key's claim expired with no recorded outcome, so the engine does not know whether it applied.", "Reconcile the operation key before sending again; the engine never runs an unknown operation twice.")),
            Self::OperationReconciled => Said::Own(Words::new("The operation key was reconciled after an unknown claim and is closed.", "Send the next act under a new operation key; the reconciled key never runs again.")),
            Self::OperationStateRefused => Said::Own(Words::new("The operation record does not allow that step from its state.", "Use the documented next act for the operation's state: a retry of a closed operation returns its recorded outcome, and an unknown one is reconciled first.")),
        }
    }
}

/// A record refusal passed up keeps the unit that owns its code: one the record itself passed up from the abstract unit is the
/// abstract unit's, as `Unit`, never `Record(Unit(..))`, so one cause has one form.
impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        match passed {
            RecordRefusal::Unit(below) => Self::Unit(below),
            own @ (RecordRefusal::AmountOverflow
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
            | RecordRefusal::ModdingUnknown) => Self::Record(own),
        }
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

impl From<base::fact::Repeated> for Refusal {
    fn from(repeated: base::fact::Repeated) -> Self {
        match repeated {
            base::fact::Repeated::Attribute => Self::FactAttributeRepeated,
        }
    }
}
