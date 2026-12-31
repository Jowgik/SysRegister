//! What a trigger kind, its declaration or its cause is refused with (design.md 4.4): the codes and their words alone, so every module
//! that passes one up names no judgment of a trigger kind.

use crate::words::{Said, Words};

/// Why a trigger kind, its declaration or its cause was refused: JG790 to JG799, JG1411 to JG1421 and JG1446 to JG1451. JG1410 (a caused kind has no
/// firing) is retired, never reused, since both caused origins fire. JG792 (a period below one, now
/// `Unsatisfiable` of the unit crate) and JG795 (a cause of another agent than its kind's: a kind names no agent) are retired and
/// never reused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The name of a trigger kind shows no character.
    KindNameBlank,
    /// The name of a trigger kind is longer than the longest key of a cause of the kind leaves it (`trigger::claim::CUSTOM_LONGEST`
    /// bytes, less what the key holds after the name).
    KindNameTooLong,
    /// A cause names a kind that is not in force in the wall.
    CauseKindNotInForce,
    /// A cause names another version of its kind than the one in force.
    CauseVersionNotInForce,
    /// A cause names a due time that is not the next one of its kind: another one, or one already started.
    CauseNotNextDue,
    /// A cause names a due time that has not come at the writer's time.
    CauseNotYetDue,
    /// A count of firings passed its largest value.
    FiringsBeyondCount,
    /// A writer that replays a record starts nothing: the record holds each act a kind caused.
    ReplayStartsNothing,
    /// A caused trigger kind (scheduled or reacting) is declared on a wall whose founding act started no automation agent: no agent
    /// would act its firing.
    NoAutomationAgent,
    /// A cause's trigger names another agent than the wall's automation agent: a fired trigger is that agent's act and no other's.
    CauseAgentNotAutomation,
    /// A scheduled cause aims at a unit that is not of the kind its origin names.
    CauseUnitNotOfKind,
    /// A scheduled cause aims at a unit that lacks a fact its kind's call names as the source of a parameter: the act has no value to
    /// state, and none is made up.
    FactMissing,
    /// A kind's call names an Operation kind the wall does not hold at that version.
    CallOperationNotHeld,
    /// A kind's call names an Operation kind that is not one State step on its one unit parameter, of the followed kind, that uses the
    /// parameter the call states.
    CallNotOneStateStep,
    /// A kind's call sources no attribute for a parameter of its Operation kind.
    CallParameterUnsourced,
    /// A kind's call sources a parameter its Operation kind does not declare.
    CallSourceNotParameter,
    /// A kind's call names an attribute the kind it follows does not declare.
    CallAttributeNotDeclared,
    /// A caused kind follows a unit kind the wall does not hold.
    FollowedKindNotHeld,
    /// A kind's call states its target attribute, but its Operation kind's one State step states another attribute or reads another
    /// parameter: the firing would state on the unit what the step names, never the call's target.
    CallStepStatesNotTarget,
    /// A signed command names a trigger kind whose origin is caused (scheduled or reacting): a signed trigger is realized only under a
    /// kind whose origin is signed (design.md section 4: the trigger kind describes "its origin, signed or caused").
    SignedTriggerNamesCausedKind,
    /// A caused trigger names a trigger kind whose origin is signed: a firing is realized only under the caused kind that fired it.
    CausedTriggerNamesSignedKind,
    /// A scheduled kind's next due time is past the range of a time: its first time, its period or the last time it fired puts the
    /// next one beyond what a number holds.
    DueBeyondRange,
    /// A cause of a shape its kind's origin does not fire: a due time or an act that names no unit, an act on a unit for a scheduled
    /// kind, or a due time on a node for a reacting kind.
    CauseNotOfOrigin,
    /// A scheduled kind is due at the time its units state under an attribute whose standing declaration is not of a time: no
    /// value of it names a due time. Refused when a wall moves to the kind (`due_holds`), when the attribute is declared again as
    /// another type while such a kind is in force (`Timed::admits`), and for a due value read that is no time. An attribute no
    /// declaration stands for is refused `AttributeNotDeclared`, its own code.
    DueAttributeNotTime,
    /// An act declares a trigger kind by its own declaration (`Declare::Kind`), the old door, retired (founder, 2026-12-17: "as this
    /// is the first public release, I don't see any reason to keep old door"): a wall takes a trigger kind only by its move act, as
    /// every kind (design.md 4.7). The act is refused whole and its refusal recorded; a stored act that applied through the door is
    /// refused the same when a writer reads its wall's record (`Timed::replayed`).
    DeclaringDoorRetired,
}

base::coded! {
    Refusal passes []
    KindNameBlank = base::Code::KindNameBlank,
    KindNameTooLong = base::Code::KindNameTooLong,
    CauseKindNotInForce = base::Code::CauseKindNotInForce,
    CauseVersionNotInForce = base::Code::CauseVersionNotInForce,
    CauseNotNextDue = base::Code::CauseNotNextDue,
    CauseNotYetDue = base::Code::CauseNotYetDue,
    FiringsBeyondCount = base::Code::FiringsBeyondCount,
    ReplayStartsNothing = base::Code::ReplayStartsNothing,
    NoAutomationAgent = base::Code::NoAutomationAgent,
    CauseAgentNotAutomation = base::Code::CauseAgentNotAutomation,
    CauseUnitNotOfKind = base::Code::CauseUnitNotOfKind,
    FactMissing = base::Code::TimedFactMissing,
    CallOperationNotHeld = base::Code::CallOperationNotHeld,
    CallNotOneStateStep = base::Code::CallNotOneStateStep,
    CallParameterUnsourced = base::Code::CallParameterUnsourced,
    CallSourceNotParameter = base::Code::CallSourceNotParameter,
    CallAttributeNotDeclared = base::Code::CallAttributeNotDeclared,
    FollowedKindNotHeld = base::Code::FollowedKindNotHeld,
    CallStepStatesNotTarget = base::Code::CallStepStatesNotTarget,
    SignedTriggerNamesCausedKind = base::Code::SignedTriggerNamesCausedKind,
    CausedTriggerNamesSignedKind = base::Code::CausedTriggerNamesSignedKind,
    DueBeyondRange = base::Code::DueBeyondRange,
    CauseNotOfOrigin = base::Code::CauseNotOfOrigin,
    DueAttributeNotTime = base::Code::DueAttributeNotTime,
    DeclaringDoorRetired = base::Code::DeclaringDoorRetired,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code, where it has words.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::KindNameBlank => Said::Own(Words::new("The trigger kind's name has no visible character.", "Give the trigger kind a name with visible characters.")),
            Self::KindNameTooLong => Said::Own(Words::new("The trigger kind's name is longer than a cause's custom key leaves room for.", "Use a shorter trigger kind name.")),
            Self::CauseKindNotInForce => Said::Own(Words::new("A cause names a trigger kind that is not in force in the organization.", "Declare the trigger kind first, or check its name.")),
            Self::CauseVersionNotInForce => Said::Own(Words::new("A cause names another version of its kind than the one in force.", "Use the version of the trigger kind in force.")),
            Self::CauseNotNextDue => Said::Own(Words::new("A cause names a due time that is not the next one of its kind, or one already started.", "Use the kind's next due time.")),
            Self::CauseNotYetDue => Said::Own(Words::new("A cause names a due time that has not come yet.", "Use a cause whose due time has come.")),
            Self::NoAutomationAgent => Said::Own(Words::new("A caused trigger kind is declared on an organization whose founding act started no automation agent.", "Start the organization with an automation agent, or declare a signed trigger kind.")),
            Self::CauseAgentNotAutomation => Said::Own(Words::new("A cause's trigger names another agent than the organization's automation agent.", "Fire the trigger as the organization's automation agent.")),
            Self::CauseUnitNotOfKind => Said::Own(Words::new("A scheduled cause aims at a unit that is not of the kind its origin names.", "Aim the cause at a unit of the followed kind.")),
            Self::FactMissing => Said::Own(Words::new("A scheduled cause aims at a unit that lacks a fact its kind's call names as a source.", "State the fact on the unit, or fix the call's source.")),
            Self::CallOperationNotHeld => Said::Own(Words::new("A kind's call names an operation kind the organization does not hold at that version.", "Declare the operation kind at that version, or call one the organization holds.")),
            Self::CallNotOneStateStep => Said::Own(Words::new("A kind's call names an operation kind that is not one state step on its one unit parameter of the followed kind using the parameter the call states.", "Call an operation kind with one state step that matches the call's unit and parameter.")),
            Self::CallParameterUnsourced => Said::Own(Words::new("A kind's call sources no value for a parameter of its operation kind.", "Add a source for every parameter of the operation kind.")),
            Self::CallSourceNotParameter => Said::Own(Words::new("A kind's call sources a parameter its operation kind does not declare.", "Source only parameters the operation kind declares.")),
            Self::CallAttributeNotDeclared => Said::Own(Words::new("A kind's call names an attribute the kind it follows does not declare.", "Name an attribute the followed kind declares.")),
            Self::FollowedKindNotHeld => Said::Own(Words::new("A caused kind follows a unit kind the organization does not hold.", "Declare the followed unit kind first, or check its name.")),
            Self::CallStepStatesNotTarget => Said::Own(Words::new("A kind's call states a target attribute, but its operation kind's state step states another attribute or reads another parameter.", "Match the call's target and the step's attribute and parameter.")),
            Self::SignedTriggerNamesCausedKind => Said::Own(Words::new("A signed command names a trigger kind whose origin is caused.", "Use a trigger kind with a signed origin, or let the caused kind fire.")),
            Self::CausedTriggerNamesSignedKind => Said::Own(Words::new("A caused trigger names a trigger kind whose origin is signed.", "Use the caused trigger kind that fired it.")),
            Self::DueBeyondRange => Said::Own(Words::new("A scheduled kind's next due time is beyond the range of a time.", "Use a first time, period and prior fires that keep the next due time in range.")),
            Self::CauseNotOfOrigin => Said::Own(Words::new("A cause has a shape its kind's origin does not fire.", "Send a cause that matches the kind's origin.")),
            Self::DueAttributeNotTime => Said::Own(Words::new("A scheduled kind's due attribute is not declared as a time.", "Declare the due attribute as a time, or use another attribute.")),
            Self::DeclaringDoorRetired => Said::Own(Words::new("An act declares a trigger kind by its own declaration, a door that is retired.", "Declare the trigger kind in the project's definitions and move each wall to it, as every kind is deployed.")),
            Self::FiringsBeyondCount | Self::ReplayStartsNothing => Said::Unsaid,
        }
    }
}
