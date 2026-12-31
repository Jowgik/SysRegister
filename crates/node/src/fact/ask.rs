//! What a caller asks a node to state.

use super::decision::Decision;
use crate::refusal::Refusal;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use base::leaf::Field;

/// What a caller asks a node to state, as stated: a fact, or the decision of the deciding act under an attribute. Nothing
/// here is checked: the engine's wall writer holds each to the declaration of its attribute by its one check, which makes the
/// checked fact the node takes, or refuses (JG056, JG060, the limit codes). An ask is outside data, as a command is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// A fact: an attribute and its value.
    Fact {
        /// The attribute.
        attribute: Uuid,
        /// The value.
        value: FactValue,
    },
    /// The decision of the deciding act, stated under an attribute declared as a yes or no.
    Approval {
        /// The attribute.
        attribute: Uuid,
        /// The decision.
        decision: Decision,
    },
}

// Each ask's case number, as its command's hash and stored form hold it: given once, read back by `AskCase::from_number`.
base::numbered!(data Ask, number, AskCase, Refusal::AskUnknown | SentAskUnknown, Ask::Fact { .. } = 1 as Fact, Ask::Approval { .. } = 2 as Approval);

impl Ask {
    /// The attribute the ask names.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        match self {
            Self::Fact { attribute, .. } | Self::Approval { attribute, .. } => *attribute,
        }
    }

    /// The fact the ask states, unchecked: an approval as the yes or no of its decision.
    #[must_use]
    pub fn fact(&self) -> Fact {
        match self {
            Self::Fact { attribute, value } => Fact::of(*attribute, value.clone()),
            Self::Approval { attribute, decision } => Fact::of(*attribute, decision.value()),
        }
    }

    /// The ask as fields of a hash: its case's number, then its fact's own fields.
    #[must_use]
    pub fn fields(&self) -> [Field<'static>; 4] {
        let [attribute, fact_type, value] = self.fact().fields();
        [Field::Int(self.number()), attribute, fact_type, value]
    }
}
