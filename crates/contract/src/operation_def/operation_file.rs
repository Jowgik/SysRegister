//! Is an operation kind as the file writes it.

use action::operation::Operation as Primitive;
use base::fact::FactType;
use serde::Deserialize;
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
    pub(super) fn parameter(&self) -> ParameterType {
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
    /// A node begins.
    Join,
    /// A member leaves a node.
    Leave,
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
        }
    }
}

/// One parameter as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterFile {
    pub(super) name: String,
    #[serde(rename = "type")]
    pub(super) kind: TypeWord,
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
#[serde(rename_all = "snake_case")]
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
    /// A unit parameter states facts.
    State {
        /// The unit parameter.
        unit: String,
        /// The facts it states.
        facts: Vec<BindFile>,
    },
    /// A unit parameter takes facts back.
    Retract {
        /// The unit parameter.
        unit: String,
        /// The facts it takes back.
        facts: Vec<BindFile>,
    },
    /// A unit parameter leaves a named node.
    Leave {
        /// The unit parameter.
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
}

impl OperationFile {
    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
