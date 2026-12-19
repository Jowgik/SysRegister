//! What an operation kind is.

use crate::operations::bound::Bound;
use crate::operations::parameter_type::ParameterType;
use crate::records::Sensitivity;
use crate::rules::Rules;
use action::operation::Operation as Primitive;
use base::fact::FactType;
use base::id::Uuid;
use std::collections::BTreeMap;

/// An operation kind: typed parameters, the grant it needs and its expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    /// The parameters, each by its name: typed by a fact type, or by the name of the unit kind its argument must be a unit of. Held by
    /// name, so a call's argument finds its parameter in one keyed read.
    pub(super) parameters: BTreeMap<String, ParameterType>,
    pub(super) grant: Primitive,
    pub(super) expansion: Vec<Bound>,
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
    pub fn parameter(&self, name: &str) -> Option<&ParameterType> {
        self.parameters.get(name)
    }

    /// Every parameter, by its name, in the order of the names.
    #[must_use]
    pub const fn typed(&self) -> &BTreeMap<String, ParameterType> {
        &self.parameters
    }

    /// The fact parameters, each with its fact type, in the order of their names.
    pub fn parameters(&self) -> impl Iterator<Item = (&str, FactType)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            ParameterType::Fact(fact_type) => Some((name.as_str(), fact_type.clone())),
            ParameterType::Unit(_kind) => None,
        })
    }

    /// The unit parameters, each with the name of the unit kind its argument must be a unit of, in the order of their names.
    pub fn unit_parameters(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.parameters.iter().filter_map(|(name, parameter)| match parameter {
            ParameterType::Fact(_fact_type) => None,
            ParameterType::Unit(kind) => Some((name.as_str(), kind.as_str())),
        })
    }

    /// The steps a call expands to, without its arguments.
    #[must_use]
    pub fn steps(&self) -> &[Bound] {
        &self.expansion
    }
}
