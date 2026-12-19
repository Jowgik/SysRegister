//! The admission of an act a kind caused.

use crate::command::content::Content;
use crate::command::initiated::Initiated;
use crate::kind_rules::act_plan::Standing;
use crate::timed::automation::Automation;
use crate::timed::firing::Firing;
use crate::timed::held::Timed;
use crate::timed::next::Next;
use crate::timed::reading::Reading;
use crate::timed::refusal::Refusal;
use base::id::Uuid;
use trigger::source::By;
use unit::triggers::{Call, Origin};

impl Timed {
    /// Whether the cause an act of this wall's writer carries is one its kind may start at the writer's time `at`: the kind in
    /// force at that version, started by the wall's automation agent and, for a scheduled kind, aimed at a unit of the kind it names
    /// whose next due time it is, come.
    ///
    /// # Errors
    /// `CauseKindNotInForce`, `CauseVersionNotInForce`, `CauseAgentNotAutomation`, `CauseUnitNotOfKind`, `CauseNotNextDue`,
    /// `CauseNotYetDue`.
    pub fn admit(&self, initiated: &Initiated, at: i64, standing: &impl Standing, content: &Content) -> Result<(), Refusal> {
        let caused = initiated.caused();
        let kind = self.triggers.in_force(caused.kind()).ok_or(Refusal::CauseKindNotInForce)?;
        if kind.version() != caused.version() {
            return Err(Refusal::CauseVersionNotInForce);
        }
        match self.automation {
            Automation::Agent(agent) if agent == initiated.agent() => {}
            Automation::Agent(_) | Automation::Unstarted => return Err(Refusal::CauseAgentNotAutomation),
        }
        match (caused.by(), kind.body().origin()) {
            (By::TimeOn { due: at_due, node: unit }, Origin::Scheduled { follows, due, calls }) => {
                if !standing.pin_of(unit).names(follows) || !Self::hands_only(content, unit) {
                    return Err(Refusal::CauseUnitNotOfKind);
                }
                let since = *self.since.get(caused.kind()).ok_or(Refusal::CauseKindNotInForce)?;
                match Self::due_of(due, since, self.fired_on(caused.kind(), unit), standing, unit)? {
                    Next::At(next) if next == at_due => {}
                    Next::At(_) | Next::Undue => return Err(Refusal::CauseNotNextDue),
                }
                if at < at_due {
                    return Err(Refusal::CauseNotYetDue);
                }
                Self::stands(calls, unit, standing)
            }
            (By::ActOn { act: _act, unit }, Origin::Reacting { follows, calls }) => {
                if !standing.pin_of(unit).names(follows) || !Self::hands_only(content, unit) {
                    return Err(Refusal::CauseUnitNotOfKind);
                }
                Self::stands(calls, unit, standing)
            }
            (By::Time(_due), Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(Refusal::CauseNotOfOrigin),
            (By::Act(_act), Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(Refusal::CauseNotOfOrigin),
            (By::ActOn { .. } | By::TimeOn { .. }, Origin::Signed) => Err(Refusal::CausedTriggerNamesSignedKind),
            (By::ActOn { .. }, Origin::Scheduled { .. }) => Err(Refusal::CauseNotOfOrigin),
            (By::TimeOn { .. }, Origin::Reacting { .. }) => Err(Refusal::CauseNotOfOrigin),
        }
    }

    /// Whether `unit` states every fact `call` names: the one refusal of a firing on a unit that lacks one.
    ///
    /// # Errors
    /// `FactMissing`; `CallParameterUnsourced` of `Firing::read`.
    fn stands(call: &Call, unit: Uuid, standing: &impl Standing) -> Result<(), Refusal> {
        match Firing::read(call, unit, standing)? {
            Reading::Read(_arguments) => Ok(()),
            Reading::Missing => Err(Refusal::FactMissing),
        }
    }

    /// Whether the call `content` makes hands `unit` and no other unit: a firing is on the one unit its cause names.
    fn hands_only(content: &Content, unit: Uuid) -> bool {
        matches!(content.handed_units(), crate::command::Realized::Kind([(_parameter, handed)]) if *handed == unit)
    }
}
