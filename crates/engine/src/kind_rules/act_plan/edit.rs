//! Holds one thing an act asks of a fact of a unit or a node.

use crate::command::FactAsk;
use base::fact::FactValue;
use base::id::Uuid;

/// One thing an act asks of a fact of a unit or a node: its attribute asserted with a value, or taken back.
#[derive(Debug, Clone)]
pub enum Edit {
    /// The attribute asserted with the value.
    Assert(Uuid, FactValue),
    /// The attribute taken back.
    Retract(Uuid),
}

impl Edit {
    /// The attribute the edit asserts or takes back.
    pub(super) const fn attribute(&self) -> Uuid {
        match self {
            Self::Assert(attribute, _) | Self::Retract(attribute) => *attribute,
        }
    }

    /// The edit a command's fact ask makes, by its stance.
    pub(super) fn of(ask: &FactAsk) -> Self {
        match ask.stance() {
            record::fact::Stance::Assert => Self::Assert(ask.attribute(), ask.value().clone()),
            record::fact::Stance::Retract => Self::Retract(ask.attribute()),
        }
    }
}
