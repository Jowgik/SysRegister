//! An operation kind declared: its parameters, its grant and its expansion judged together.

use crate::operations::bound::Bound;
use crate::operations::declaring::Declaring;
use crate::operations::kind::Operation;
use crate::operations::parameter::Parameter;
use crate::operations::parameter_type::ParameterType;
use crate::operations::step::{Action, Step};
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use action::operation::Operation as Primitive;
use base::id::Uuid;
use base::text::named;
use std::collections::BTreeMap;

impl ParameterType {
    /// The type with the name of its unit kind held to what a text column takes.
    fn checked(&self) -> Result<Self, Refusal> {
        Ok(match self {
            Self::Fact(fact_type) => Self::Fact(fact_type.clone()),
            Self::Unit(kind) => Self::Unit(named(kind)?),
        })
    }
}

impl Parameter {
    /// The parameter with each name in it held to what a text column takes.
    fn checked(&self) -> Result<Self, Refusal> {
        Ok(match self {
            Self::Required(required) => Self::Required(required.checked()?),
            Self::Optional(optional) => Self::Optional(optional.checked()?),
            Self::List(fields) => {
                if fields.is_empty() {
                    return Err(Refusal::ListWithoutField);
                }
                Self::List(fields.iter().map(|(name, field)| Ok((named(name)?, field.checked()?))).collect::<Result<BTreeMap<_, _>, Refusal>>()?)
            }
        })
    }
}

impl Operation {
    /// An operation kind from its parameters in order, each typed by a fact type or by a unit kind and given in every call, the grant it
    /// needs, its expansion of primitives that always run and the attributes its actions may state facts of: `varying` of those. The
    /// attributes are always stated: an empty list is the developer's own choice that no action of the kind states a fact, never a
    /// default and never "any".
    ///
    /// # Errors
    /// `Refused` of `AttributeRepeated`, `ParameterRepeated` (a name used by two parameters, a unit parameter's included), `ExpansionEmpty`, `ParameterUnknown`
    /// for a step that reads a parameter not declared, `ParameterUnused` for a parameter, a unit parameter included, no step reads, or
    /// `GrantNotInExpansion`; `UnitUnknown` for a step, of any primitive, that names a unit no earlier step makes and no unit parameter or
    /// unit field names, or for a Leave of a node no earlier step names; `UnitRepeated` for a unit made
    /// twice or under a unit parameter's name, or a node named twice; `AmountNotAnAmount` for a path whose amount parameter is no Amount;
    /// `StepStatesNothing` for a State or Retract step that names no fact; `JoinHoldsNoState` for a Join step that states no fact, so the
    /// node it begins holds no state.
    pub fn declared(parameters: &[(&str, ParameterType)], grant: Primitive, expansion: Vec<Bound>, attributes: &[(Uuid, Sensitivity)]) -> Result<Self, Refusal> {
        let parameters: Vec<(&str, Parameter)> = parameters.iter().map(|(name, required)| (*name, Parameter::Required(required.clone()))).collect();
        Self::varying(&parameters, grant, expansion.into_iter().map(Step::from).collect(), attributes)
    }

    /// An operation kind whose expansion may vary with what a call gives (ADR 0018): its parameters required, optional or lists, its
    /// steps guarded by an optional parameter's presence, repeated over a list, or calls of other operation kinds. The one door to a
    /// declared operation kind. What a nested call asks of the kind it calls is judged where that kind is held (`Chain::of`), the
    /// grant of a kind that calls another among it.
    ///
    /// # Errors
    /// As `declared`; also `ParameterRepeated` for a field named as a parameter, `ListWithoutField`, `ParameterUnused` for a field no
    /// step reads, `GuardNotOptional` for a guard on a parameter that is not optional, `OptionalOutsideGuard` for a step that reads an
    /// optional parameter, or a unit or node made under its guard, and is not guarded by it, `EachNotOverList` for an `each` over a
    /// parameter that is no list, and `ExpansionEmpty` for an `each` with no step.
    pub fn varying(parameters: &[(&str, Parameter)], grant: Primitive, expansion: Vec<Step>, attributes: &[(Uuid, Sensitivity)]) -> Result<Self, Refusal> {
        let mut typed = BTreeMap::new();
        for (name, parameter) in parameters {
            if typed.insert(named(name)?, parameter.checked()?).is_some() {
                return Err(Refusal::ParameterRepeated);
            }
        }
        for parameter in typed.values() {
            match parameter {
                Parameter::Required(_) | Parameter::Optional(_) => {}
                Parameter::List(fields) => {
                    if fields.keys().any(|field| typed.contains_key(field)) {
                        return Err(Refusal::ParameterRepeated);
                    }
                }
            }
        }
        if expansion.is_empty() {
            return Err(Refusal::ExpansionEmpty);
        }
        let mut declaring = Declaring::of(&typed);
        for step in &expansion {
            declaring.step(step)?;
        }
        declaring.all_used()?;
        let calls = expansion.iter().flat_map(Step::inner).any(|once| match once.action() {
            Action::Primitive(_) => false,
            Action::Call(_) => true,
        });
        if !calls && !declaring.called().contains(&grant) {
            return Err(Refusal::GrantNotInExpansion);
        }
        let mut described = BTreeMap::new();
        for (attribute, mark) in attributes {
            if described.insert(*attribute, mark.clone()).is_some() {
                return Err(Refusal::AttributeRepeated);
            }
        }
        Ok(Self { parameters: typed, grant, expansion, guards: Rules::none(Over::Time), attributes: described })
    }
}
