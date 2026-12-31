//! Whether a kind's call holds to the kinds of the wall.

use crate::kind_rules::kinds::{Held, HeldFacts, HeldKind, WallKinds};
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use crate::timed::target::Target;
use base::id::Uuid;
use unit::operations::{Action, Bound, Once, Parameter, ParameterType, Step};
use unit::triggers::Call;

impl Timed {
    /// Whether the call of a kind that follows the unit kind `follows` holds to the kinds `kinds` holds: the followed kind is held;
    /// the Operation kind it names is held at that version and is one State step that uses the parameter the call states; every
    /// parameter of the operation has a source and no source names another parameter; and the attribute the act states and each
    /// source are among the attributes the followed kind declares.
    ///
    /// # Errors
    /// `FollowedKindNotHeld`, `CallOperationNotHeld`, `CallNotOneStateStep`, `CallParameterUnsourced`, `CallSourceNotParameter`,
    /// `CallAttributeNotDeclared`, `CallStepStatesNotTarget`.
    pub(super) fn call_holds(follows: &str, call: &Call, kinds: &WallKinds) -> Result<(), Refusal> {
        let followed = kinds.in_force(follows).ok_or(Refusal::FollowedKindNotHeld)?;
        // The attributes a unit or a node of the followed kind states, keyed: an entity's or an agent's fact attributes, a
        // membership's node facts and its state.
        let declared: std::collections::BTreeSet<Uuid> = match Target::followed(followed)? {
            Target::Unit => match followed.unit_facts() {
                crate::kind_rules::kinds::UnitFacts::Described(attributes) => attributes.into_iter().collect(),
                crate::kind_rules::kinds::UnitFacts::NoneOwn => return Err(Refusal::FollowedKindNotHeld),
            },
            Target::Node => followed.named_attributes().into_iter().collect(),
            Target::Unitless => return Err(Refusal::FollowedKindNotHeld),
        };
        let operation = match kinds.in_force(call.operation()) {
            Some(Held::Operation(held)) if held.version() == call.version() => held.body(),
            Some(Held::Operation(_) | Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Transaction(_) | Held::Trigger(_)) | None => return Err(Refusal::CallOperationNotHeld),
        };
        // The one unit parameter of the operation, read whole: none or several is no unit the call can state on.
        let mut units = operation.unit_parameters();
        let only_unit = match (units.next(), units.next()) {
            (Some(only), None) => Some(only),
            (None, None | Some(..)) | (Some(..), Some(..)) => None,
        };
        // The one step the call may make is a primitive that always runs: a guarded step, one repeated over a list or a nested call is no
        // State step of the followed unit.
        let steps: Vec<&Bound> = operation
            .steps()
            .iter()
            .map(|step| match step {
                Step::Once(Once::Always(Action::Primitive(bound))) => Ok(bound),
                Step::Once(Once::Always(Action::Call(_)) | Once::When { .. }) | Step::Each { .. } => Err(Refusal::CallNotOneStateStep),
            })
            .collect::<Result<_, _>>()?;
        match steps.as_slice() {
            [step] if step.uses().first().is_some_and(|used| *used == call.stated()) => match step {
                Bound::State { unit, facts } if only_unit.is_some_and(|(name, kind)| *unit == name && kind == follows) => {
                    // The one State step states exactly the call's target, from the parameter the call states: a firing states the
                    // target on the unit, never a fact the call reads its argument from.
                    match facts.as_slice() {
                        [(attribute, parameter)] if *attribute == call.target() && parameter == call.stated() => {}
                        [] => return Err(Refusal::CallStepStatesNotTarget),
                        [_one] => return Err(Refusal::CallStepStatesNotTarget),
                        [_first, _second, ..] => return Err(Refusal::CallStepStatesNotTarget),
                    }
                }
                Bound::State { .. } | Bound::Start { .. } | Bound::Join { .. } | Bound::JoinInto { .. } | Bound::Path { .. } | Bound::Retract { .. } | Bound::Leave { .. } => return Err(Refusal::CallNotOneStateStep),
            },
            [] => return Err(Refusal::CallNotOneStateStep),
            [_one] => return Err(Refusal::CallNotOneStateStep),
            [_first, _second, ..] => return Err(Refusal::CallNotOneStateStep),
        }
        for (parameter, _type) in operation.parameters() {
            if call.source(parameter).is_none() {
                return Err(Refusal::CallParameterUnsourced);
            }
        }
        // Each source once: a parameter of the operation, read from an attribute the followed kind declares (a keyed read of each).
        for (parameter, attribute) in call.sources() {
            if !matches!(operation.parameter(parameter), Some(Parameter::Required(ParameterType::Fact(..)))) {
                return Err(Refusal::CallSourceNotParameter);
            }
            if !declared.contains(&attribute) {
                return Err(Refusal::CallAttributeNotDeclared);
            }
        }
        if !declared.contains(&call.target()) {
            return Err(Refusal::CallAttributeNotDeclared);
        }
        Ok(())
    }
}
