//! What an operation kind is.

use crate::operations::parameter::Parameter;
use crate::operations::parameter_type::ParameterType;
use crate::operations::step::{Action, Once, Step};
use crate::records::Sensitivity;
use crate::rules::Rules;
use action::operation::Operation as Primitive;
use base::fact::FactType;
use base::id::Uuid;
use std::collections::BTreeMap;

/// An operation kind: typed parameters, the grant it needs and its expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    /// The parameters, each by its name: what a call must give for it, typed by a fact type, by the name of the unit kind its argument
    /// must be a unit of, or by the fields of a list's items. Held by name, so a call's argument finds its parameter in one keyed read.
    pub(super) parameters: BTreeMap<String, Parameter>,
    pub(super) grant: Primitive,
    pub(super) expansion: Vec<Step>,
    /// The time guards it declares, in the order declared; none unless it declares some.
    pub(super) guards: Rules,
    /// The attributes of the facts its actions may state, each marked sensitive or not.
    pub(super) attributes: BTreeMap<Uuid, Sensitivity>,
}

impl crate::records::Describes for Operation {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        &self.attributes
    }
}

impl Operation {
    /// The time guards, in the order declared.
    #[must_use]
    pub const fn guards(&self) -> &Rules {
        &self.guards
    }

    /// The grant a call needs.
    #[must_use]
    pub fn grant(&self) -> Primitive {
        self.grant.clone()
    }

    /// The parameter named `name`, when the kind declares one.
    #[must_use]
    pub fn parameter(&self, name: &str) -> Option<&Parameter> {
        self.parameters.get(name)
    }

    /// Every parameter, by its name, in the order of the names.
    #[must_use]
    pub const fn typed(&self) -> &BTreeMap<String, Parameter> {
        &self.parameters
    }

    /// The fact parameters every call gives, each with its fact type, in the order of their names.
    pub fn parameters(&self) -> impl Iterator<Item = (&str, FactType)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            Parameter::Required(ParameterType::Fact(fact_type)) => Some((name.as_str(), fact_type.clone())),
            Parameter::Required(ParameterType::Unit(_)) | Parameter::Optional(_) | Parameter::List(_) => None,
        })
    }

    /// The unit parameters every call gives, each with the name of the unit kind its argument must be a unit of, in the order of their
    /// names.
    pub fn unit_parameters(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            Parameter::Required(ParameterType::Unit(kind)) => Some((name.as_str(), kind.as_str())),
            Parameter::Required(ParameterType::Fact(_)) | Parameter::Optional(_) | Parameter::List(_) => None,
        })
    }

    /// The optional parameters, each with its type, in the order of their names.
    pub fn optional_parameters(&self) -> impl Iterator<Item = (&str, &ParameterType)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            Parameter::Optional(optional) => Some((name.as_str(), optional)),
            Parameter::Required(_) | Parameter::List(_) => None,
        })
    }

    /// The list parameters, each with the fields of its items, in the order of their names.
    pub fn list_parameters(&self) -> impl Iterator<Item = (&str, &BTreeMap<String, ParameterType>)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            Parameter::List(fields) => Some((name.as_str(), fields)),
            Parameter::Required(_) | Parameter::Optional(_) => None,
        })
    }

    /// The steps a call expands to, without its arguments.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.expansion
    }

    /// Whether every call of the kind has the same steps: each parameter required, each step a primitive that always runs. Such a kind
    /// needs its one grant and no other (design.md 4.5: "one grant for an operation called at a level"); any other kind needs the
    /// grant of every primitive and every operation kind its call expands to (ADR 0018, Grants).
    #[must_use]
    pub fn fixed(&self) -> bool {
        let every_required = self.parameters.values().all(|parameter| match parameter {
            Parameter::Required(_) => true,
            Parameter::Optional(_) | Parameter::List(_) => false,
        });
        every_required
            && self.expansion.iter().all(|step| match step {
                Step::Once(Once::Always(Action::Primitive(_))) => true,
                Step::Once(Once::Always(Action::Call(_)) | Once::When { .. }) | Step::Each { .. } => false,
            })
    }
}
