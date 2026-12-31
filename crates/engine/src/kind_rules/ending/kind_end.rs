//! One step of a kind's end, as an act states it.

use crate::command::{ActFact, ActFacts};
use crate::declaration::fact::{FactDeclarationRow, StatedLimits};
use crate::declaration::refusal::FactRefusal;
use crate::kind_rules::carried::{given, keyed};
use crate::kind_rules::ending::attributes::{ENDS, KIND, STEP};
use crate::kind_rules::ending::step::{EndStep, EndStepCase};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;

/// One step of a kind's end: the kind's name and the step. The act that states it holds who takes it, why and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindEnd {
    kind: String,
    step: EndStep,
}

impl KindEnd {
    /// The step `step` of the end of the kind named `kind`.
    #[must_use]
    pub fn of(kind: &str, step: EndStep) -> Self {
        Self { kind: kind.to_owned(), step }
    }

    /// The kind's name.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The step.
    #[must_use]
    pub const fn step(&self) -> &EndStep {
        &self.step
    }

    /// The facts the act's action states: the step, the kind and, for a moved end, the end.
    ///
    /// # Errors
    /// The fact type's refusal of the name or of a time before 1970.
    pub fn facts(&self) -> Result<Vec<ActFact>, base::refusal::Refusal> {
        let mut facts = vec![ActFact::new(STEP, FactValue::number(self.step.number())), ActFact::new(KIND, FactValue::text(self.kind.as_str())?)];
        match self.step {
            EndStep::EndsAt(at) => facts.push(ActFact::new(ENDS, FactValue::time(at)?)),
            EndStep::Deprecated | EndStep::Kept => {}
        }
        Ok(facts)
    }

    /// Whether `attribute` is one the engine states for a step of a kind's end, which no kind describes.
    #[must_use]
    pub const fn owns(attribute: Uuid) -> bool {
        matches!(attribute, STEP | KIND | ENDS)
    }

    /// Whether the action's `facts` mark the act as taking a step of a kind's end: they state which step.
    pub(crate) fn marked(facts: &ActFacts) -> bool {
        facts.states(STEP)
    }

    /// The step the action's `facts` state, none when they state none.
    ///
    /// # Errors
    /// As `stored`.
    pub(crate) fn read(facts: &ActFacts) -> Result<Option<Self>, Rule> {
        if Self::marked(facts) { Self::stored(facts.stated().map(|fact| (fact.attribute(), fact.value()))).map(Some) } else { Ok(None) }
    }

    /// The step the facts `facts` of one action state, those of other attributes left unread: the one reading, of an act the writer judges
    /// and of a sealed one.
    ///
    /// # Errors
    /// `BodyMalformed` for a missing value, one of the wrong type, one stated twice, a number no step has, or an end stated by a step that
    /// moves none.
    pub(crate) fn stored<'f>(facts: impl Iterator<Item = (Uuid, &'f FactValue)>) -> Result<Self, Rule> {
        let (stated, repeated) = keyed(facts.filter(|(attribute, _value)| Self::owns(*attribute)));
        if repeated {
            return Err(Rule::BodyMalformed);
        }
        let case = EndStepCase::from_number(given(&stated, STEP)?.number_or(Rule::BodyMalformed)?)?;
        let step = match (case, stated.get(&ENDS)) {
            (EndStepCase::Deprecated, None) => EndStep::Deprecated,
            (EndStepCase::EndsAt, Some(at)) => EndStep::EndsAt(at.time_or(Rule::BodyMalformed)?),
            (EndStepCase::Kept, None) => EndStep::Kept,
            (EndStepCase::Deprecated | EndStepCase::Kept, Some(_)) | (EndStepCase::EndsAt, None) => return Err(Rule::BodyMalformed),
        };
        Ok(Self { kind: given(&stated, KIND)?.text_or(Rule::BodyMalformed)?.to_owned(), step })
    }

    /// The declarations the engine holds for the wall so that its acts can take a step of a kind's end, with no act to declare them,
    /// numbered from `first_line`: of these constants and limits alone, as those of a carried version are (`Carried::built_in`).
    ///
    /// # Errors
    /// The record unit's refusal of a line, or the declaration's of a limit.
    pub(crate) fn built_in(wall: Uuid, first_line: i64) -> Result<Vec<FactDeclarationRow<Read>>, FactRefusal> {
        let text_most = i64::try_from(base::text::LIMIT).map_err(|_too_large| FactRefusal::LimitOutOfType)?;
        let step = StatedLimits::number(EndStepCase::Deprecated.number(), EndStepCase::Kept.number());
        let kind = StatedLimits::text(1, text_most, crate::declaration::format::first());
        let ends = StatedLimits::time(0, i64::MAX);
        [(STEP, step), (KIND, kind), (ENDS, ends)].into_iter().zip(first_line..).map(|((attribute, stated), line)| FactDeclarationRow::<Read>::stored(wall, wall, line, attribute, &stated)).collect()
    }
}
