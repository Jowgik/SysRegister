//! Shapes the parts of an act from the engine's read of it.

use super::answers::{ActFactAnswer, ArgumentAnswer, CallAnswer, ChangedAnswer, HandedAnswer, JoinedAnswer, MovedAnswer};
use crate::anchored::{BlockAnswer, ProofAnswer};
use crate::refusal::Refusal;
use crate::wire::base64;
use base::mark::Read as Marked;
use engine::command::Argument;
use engine::read::{Call, Changed, Sealing};
use node::change::{Change, Step};
use record::fact::FactRow;
use record::value::HoldingRow;

/// The block that seals an act, as every answer shows a block, or none when no block seals it yet.
#[must_use]
pub fn sealing_block(sealing: &Sealing) -> Option<BlockAnswer> {
    match sealing {
        Sealing::Sealed(block) => Some(BlockAnswer::of(block)),
        Sealing::Unsealed => None,
    }
}

impl ChangedAnswer {
    /// The version `changed` made, with its proof.
    ///
    /// # Errors
    /// `CountBeyondRange` (the seal's) for a proof's place that does not fit 63 bits.
    pub fn of(changed: &Changed) -> Result<Self, Refusal> {
        let version = changed.version();
        Ok(Self { unit: version.unit().to_string(), version: version.version(), leaf: base64(&version.leaf()), proof: ProofAnswer::of(changed.proof())? })
    }
}

impl ActFactAnswer {
    /// The fact row `row`, its value as stored.
    #[must_use]
    pub fn of(row: &FactRow<Marked>) -> Self {
        Self {
            unit: row.unit().to_string(),
            attribute: row.attribute().to_string(),
            value_type: row.value().fact_type().number(),
            value: base64(&row.value().encode()),
            stance: row.stance().number(),
            line: row.line(),
        }
    }
}

impl JoinedAnswer {
    /// The membership row `change`.
    #[must_use]
    pub fn of(change: &Change<Marked>) -> Self {
        let joined = match change.step() {
            Step::Join => true,
            Step::Leave => false,
        };
        Self { node: change.node().to_string(), member: change.member().id().to_string(), joined, count_after: change.count_after() }
    }
}

impl MovedAnswer {
    /// The line of value `row`.
    #[must_use]
    pub fn of(row: &HoldingRow<Marked>) -> Self {
        Self { unit: row.unit().to_string(), measure: row.measure().to_string(), amount: row.amount(), balance: row.balance() }
    }
}

impl ArgumentAnswer {
    /// The argument of the parameter `name`.
    fn of(name: &str, argument: &Argument) -> Self {
        match argument {
            Argument::Shown(value) => Self { name: String::from(name), shown: true, value_type: Some(value.fact_type().number()), value: Some(base64(&value.encode())) },
            Argument::Withheld => Self { name: String::from(name), shown: false, value_type: None, value: None },
        }
    }
}

impl CallAnswer {
    /// A call of the case `case` that names no operation kind, with the code of its refusal when it has one.
    fn unnamed(case: &str, code: Option<String>) -> Self {
        Self { case: String::from(case), name: None, version: None, code, arguments: Vec::new(), units: Vec::new() }
    }

    /// What an act called: `call`, or none when no command is stored with the act.
    #[must_use]
    pub fn of(call: Option<&Call>) -> Self {
        match call {
            None => Self::unnamed("unkept", None),
            Some(Call::Generic) => Self::unnamed("generic", None),
            Some(Call::Unread(refusal)) => Self::unnamed("unread", Some(String::from(Refusal::from(refusal.clone()).code()))),
            Some(Call::Kind(made)) => Self {
                case: String::from("kind"),
                name: Some(String::from(made.name())),
                version: Some(made.version()),
                code: None,
                arguments: made.arguments().iter().map(|(name, argument)| ArgumentAnswer::of(name, argument)).collect(),
                units: made.units().iter().map(|(name, unit)| HandedAnswer { name: name.clone(), unit: unit.to_string() }).collect(),
            },
        }
    }
}
