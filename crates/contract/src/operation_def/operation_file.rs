//! Is an operation kind as the file writes it.

use action::operation::Operation as Primitive;
use base::fact::FactType;
use serde::Deserialize;
use std::collections::BTreeMap;
use unit::operations::ParameterType;

/// What a parameter is typed by, as the file writes it: a fact type by its word, or `{"unit": "Kind"}` for an existing unit of a kind.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeWord {
    /// A time.
    Time,
    /// An amount in minor units.
    Amount,
    /// A yes or no.
    YesNo,
    /// A text.
    Text,
    /// Bytes.
    Bytes,
    /// A whole number.
    Number,
    /// A decimal.
    Decimal,
    /// An existing unit of the kind of this name.
    Unit(String),
}

impl TypeWord {
    /// The engine's parameter type.
    pub(crate) fn parameter(&self) -> ParameterType {
        match self {
            Self::Time => ParameterType::Fact(FactType::Time),
            Self::Amount => ParameterType::Fact(FactType::Amount),
            Self::YesNo => ParameterType::Fact(FactType::YesNo),
            Self::Text => ParameterType::Fact(FactType::Text),
            Self::Bytes => ParameterType::Fact(FactType::Bytes),
            Self::Number => ParameterType::Fact(FactType::Number),
            Self::Decimal => ParameterType::Fact(FactType::Decimal),
            Self::Unit(kind) => ParameterType::Unit(kind.clone()),
        }
    }

    /// The fact type the word names, when it names a fact type and not a unit kind.
    pub(crate) const fn fact_type(&self) -> Option<FactType> {
        match self {
            Self::Time => Some(FactType::Time),
            Self::Amount => Some(FactType::Amount),
            Self::YesNo => Some(FactType::YesNo),
            Self::Text => Some(FactType::Text),
            Self::Bytes => Some(FactType::Bytes),
            Self::Number => Some(FactType::Number),
            Self::Decimal => Some(FactType::Decimal),
            Self::Unit(_) => None,
        }
    }
}

/// The grant an operation needs, as the file writes it: one of the unit primitives its steps call.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantWord {
    /// A unit starts.
    Start,
    /// A unit states a fact.
    State,
    /// A unit takes a fact back.
    Retract,
    /// A node begins, or a unit joins a node that stands.
    Join,
    /// A member leaves a node.
    Leave,
    /// Value moves from one unit to another (the engine's `Move`).
    Transfer,
}

impl GrantWord {
    /// The engine's primitive.
    pub(super) const fn primitive(&self) -> Primitive {
        match self {
            Self::Start => Primitive::Start,
            Self::State => Primitive::State,
            Self::Retract => Primitive::Retract,
            Self::Join => Primitive::Join,
            Self::Leave => Primitive::Leave,
            Self::Transfer => Primitive::Move,
        }
    }
}

/// One field of a list parameter's item, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldFile {
    pub(super) name: String,
    #[serde(rename = "type")]
    pub(super) kind: TypeWord,
}

/// One parameter as the file writes it: required, optional (given only under its presence guard), or a typed list of items.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterFile {
    pub(super) name: String,
    #[serde(rename = "type")]
    pub(super) kind: Option<TypeWord>,
    pub(super) optional: Option<bool>,
    pub(super) list: Option<Vec<FieldFile>>,
}

impl ParameterFile {
    /// Whether the parameter may be left out.
    pub(super) fn optional(&self) -> bool {
        matches!(self.optional, Some(true))
    }

    /// The parameter's name and its unit kind's, when it is a required unit parameter.
    fn unit(&self) -> Option<(&str, &str)> {
        if self.optional() || self.list.is_some() {
            return None;
        }
        match self.kind.as_ref()? {
            TypeWord::Unit(kind) => Some((self.name.as_str(), kind.as_str())),
            TypeWord::Time | TypeWord::Amount | TypeWord::YesNo | TypeWord::Text | TypeWord::Bytes | TypeWord::Number | TypeWord::Decimal => None,
        }
    }
}

/// A fact a step states and the parameter that gives its value, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindFile {
    pub(super) fact: String,
    pub(super) parameter: String,
}

/// One step of the expansion as the file writes it: the one key names the primitive, as `Bound`'s cases do.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum StepWord {
    /// A unit is made under a kind, stating facts.
    Start {
        /// The name later steps call the unit by.
        unit: String,
        /// The unit kind.
        kind: String,
        /// The facts it states.
        facts: Vec<BindFile>,
    },
    /// A node begins, its node unnamed.
    Join {
        /// The membership kind.
        kind: String,
        /// The first member.
        first: String,
        /// The others.
        others: Vec<String>,
        /// The facts it states.
        facts: Vec<BindFile>,
    },
    /// A node begins and is named so a later leave can name it.
    JoinNamed {
        /// The node's name.
        node: String,
        /// The membership kind.
        kind: String,
        /// The first member.
        first: String,
        /// The others.
        others: Vec<String>,
        /// The facts it states.
        facts: Vec<BindFile>,
    },
    /// A unit states facts.
    State {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// The facts it states.
        facts: Vec<BindFile>,
    },
    /// A unit takes facts back.
    Retract {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// The facts it takes back.
        facts: Vec<BindFile>,
    },
    /// A unit leaves a named node.
    Leave {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// The node's name.
        node: String,
    },
    /// Value moves from one account to another (the engine's path; founder, 2026-12-01: "yes. transfer is an act, no?").
    Transfer {
        /// The account parameter the amount leaves.
        from: String,
        /// The account parameter the amount reaches.
        to: String,
        /// The currency, named as the file names a measure (`Names::measure`).
        currency: String,
        /// The amount parameter.
        amount: String,
    },
    /// Units join a node that stands, handed in as a unit parameter of its membership kind (ADR 0020).
    JoinInto {
        /// The unit parameter that hands in the node.
        node: String,
        /// The first unit that joins: a unit parameter, or a unit an earlier step makes.
        first: String,
        /// The others, each named as the first is.
        others: Vec<String>,
    },
    /// A step that runs only when the optional parameter is given (ADR 0018).
    When {
        /// The optional parameter whose presence guards the step.
        parameter: String,
        /// The step that runs when it is present.
        step: Box<StepWord>,
    },
    /// Steps repeated once for each item of the list parameter (ADR 0018).
    Each {
        /// The list parameter.
        list: String,
        /// The steps of one item.
        steps: Vec<StepWord>,
    },
    /// A call of another operation kind, each of its parameters mapped to a parameter or field of this kind (ADR 0018).
    Call {
        /// The operation kind called.
        operation: String,
        /// Each parameter of the called kind, with the name it is read from here.
        arguments: BTreeMap<String, String>,
    },
}

impl StepWord {
    /// The parameters whose nodes the step and its inner steps join units into, when they join a node that stands.
    fn node_joined_into<'a>(&'a self, out: &mut Vec<&'a String>) {
        match self {
            Self::JoinInto { node, .. } => out.push(node),
            Self::When { step, .. } => step.node_joined_into(out),
            Self::Each { steps, .. } => {
                for step in steps {
                    step.node_joined_into(out);
                }
            }
            Self::Start { .. }
            | Self::Join { .. }
            | Self::JoinNamed { .. }
            | Self::State { .. }
            | Self::Retract { .. }
            | Self::Leave { .. }
            | Self::Transfer { .. }
            | Self::Call { .. } => {}
        }
    }
}

/// One attribute the operation's steps may state, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeFile {
    pub(super) name: String,
    pub(super) sensitive: bool,
}

/// An operation kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationFile {
    pub(super) name: String,
    pub(super) grant: GrantWord,
    pub(super) parameters: Vec<ParameterFile>,
    pub(super) steps: Vec<StepWord>,
    pub(super) attributes: Vec<AttributeFile>,
    /// The time guards: each reads the act's time and is judged before the timed act runs (design.md 4.3).
    pub(super) guards: Option<Vec<crate::definitions::rule_def::RuleFile>>,
}

impl OperationFile {
    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Each parameter that hands in a node the steps join units into, with the kind it is typed by. A name that is no unit parameter is
    /// not here: the kind unit refuses its step where the body is made (`UnitUnknown`).
    pub(crate) fn nodes_joined(&self) -> impl Iterator<Item = (String, String)> {
        let units: BTreeMap<&str, &str> = self.parameters.iter().filter_map(ParameterFile::unit).collect();
        let mut nodes: Vec<&str> = Vec::new();
        for step in &self.steps {
            let mut found = Vec::new();
            step.node_joined_into(&mut found);
            nodes.extend(found.into_iter().map(String::as_str));
        }
        nodes.into_iter().filter_map(move |node| units.get(node).map(|kind| (node.to_owned(), (*kind).to_owned()))).collect::<Vec<_>>().into_iter()
    }
}
