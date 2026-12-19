//! An operation kind declared: its parameters, its grant and its expansion judged together.

use crate::operations::bound::Bound;
use crate::operations::kind::Operation;
use crate::operations::node_name::NodeName;
use crate::operations::parameter_type::ParameterType;
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use action::operation::Operation as Primitive;
use base::fact::FactType;
use base::id::Uuid;
use base::text::named;
use std::collections::{BTreeMap, BTreeSet};

impl Operation {
    /// A unit a step names: made by an earlier step, or a unit parameter, which the call then reads.
    fn placed(name: &str, made: &BTreeSet<String>, kinds: &BTreeMap<String, String>, used: &mut BTreeSet<String>) -> Result<(), Refusal> {
        if made.contains(name) {
            return Ok(());
        }
        Self::held(name, kinds, used)
    }

    /// A unit a step names that must be an existing unit: a unit parameter, which the call then reads.
    fn held(name: &str, kinds: &BTreeMap<String, String>, used: &mut BTreeSet<String>) -> Result<(), Refusal> {
        if kinds.contains_key(name) {
            let _seen = used.insert(name.to_owned());
            Ok(())
        } else {
            Err(Refusal::UnitUnknown)
        }
    }

    /// An operation kind from its parameters in order, each typed by a fact type or by a unit kind, the grant it needs, its expansion and
    /// the attributes its actions may state facts of: the one door to a declared operation kind. The attributes are always stated: an
    /// empty list is the developer's own choice that no action of the kind states a fact, never a default and never "any".
    ///
    /// # Errors
    /// `Refused` of `AttributeRepeated`, `ParameterRepeated` (a name used by two parameters, a unit parameter's included), `ExpansionEmpty`, `ParameterUnknown`
    /// for a step that reads a parameter not declared, `ParameterUnused` for a parameter, a unit parameter included, no step reads, or
    /// `GrantNotInExpansion`; `UnitUnknown` for a step that names a unit no earlier step makes and no unit parameter names, for a State,
    /// Retract or Leave of a unit that is no unit parameter, or for a Leave of a node no earlier step names; `UnitRepeated` for a unit made
    /// twice or under a unit parameter's name, or a node named twice; `AmountNotAnAmount` for a path whose amount parameter is no Amount;
    /// `StepStatesNothing` for a State or Retract step that names no fact; `JoinHoldsNoState` for a Join step that states no fact, so the
    /// node it begins holds no state.
    pub fn declared(parameters: &[(&str, ParameterType)], grant: Primitive, expansion: Vec<Bound>, attributes: &[(Uuid, Sensitivity)]) -> Result<Self, Refusal> {
        let mut types = BTreeMap::new();
        let mut kinds: BTreeMap<String, String> = BTreeMap::new();
        let mut typed = BTreeMap::new();
        for (name, parameter) in parameters {
            let name = named(name)?;
            let checked = match parameter {
                ParameterType::Fact(fact_type) => {
                    let _new = types.insert(name.clone(), fact_type.clone());
                    ParameterType::Fact(fact_type.clone())
                }
                ParameterType::Unit(kind) => {
                    let kind = named(kind)?;
                    let _new = kinds.insert(name.clone(), kind.clone());
                    ParameterType::Unit(kind)
                }
            };
            if typed.insert(name, checked).is_some() {
                return Err(Refusal::ParameterRepeated);
            }
        }
        if expansion.is_empty() {
            return Err(Refusal::ExpansionEmpty);
        }
        let mut used = BTreeSet::new();
        let mut used_units = BTreeSet::new();
        let mut made = BTreeSet::new();
        let mut nodes = BTreeSet::new();
        let mut called = BTreeSet::new();
        for step in &expansion {
            let _first_of_its_primitive = called.insert(step.operation());
            for name in step.uses() {
                if !types.contains_key(name) {
                    return Err(Refusal::ParameterUnknown);
                }
                let _seen = used.insert(name.to_owned());
            }
            match step {
                Bound::Start { unit, .. } => {
                    if kinds.contains_key(unit) || !made.insert(unit.clone()) {
                        return Err(Refusal::UnitRepeated);
                    }
                }
                Bound::Join { node, members, facts, .. } => {
                    for member in members {
                        Self::placed(member, &made, &kinds, &mut used_units)?;
                    }
                    if facts.is_empty() {
                        return Err(Refusal::JoinHoldsNoState);
                    }
                    if let NodeName::Named(node) = node
                        && !nodes.insert(node.clone())
                    {
                        return Err(Refusal::UnitRepeated);
                    }
                }
                Bound::Path { amount, from, to, .. } => {
                    Self::placed(from, &made, &kinds, &mut used_units)?;
                    Self::placed(to, &made, &kinds, &mut used_units)?;
                    if types.get(amount) != Some(&FactType::Amount) {
                        return Err(Refusal::AmountNotAnAmount);
                    }
                }
                Bound::State { unit, facts } | Bound::Retract { unit, facts } => {
                    if facts.is_empty() {
                        return Err(Refusal::StepStatesNothing);
                    }
                    Self::held(unit, &kinds, &mut used_units)?;
                }
                Bound::Leave { unit, node } => {
                    Self::held(unit, &kinds, &mut used_units)?;
                    if !nodes.contains(node) {
                        return Err(Refusal::UnitUnknown);
                    }
                }
            }
        }
        if used.len() != types.len() || used_units.len() != kinds.len() {
            return Err(Refusal::ParameterUnused);
        }
        if !called.contains(&grant) {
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
