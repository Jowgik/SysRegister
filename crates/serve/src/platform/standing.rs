//! Where a product stands (ADR 0011, ADR 0017).

use super::stated::Stated;
use base::fact::FactValue;
use base::id::Uuid;
use contract::attributes::ORGANIZATION;
use contract::refusal::Refusal;
use contract::state::{STATE, State};
use std::collections::BTreeMap;

/// Where a product stands (ADR 0011, ADR 0017), as its STATE fact on the platform wall says it: the Product kind's four states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The product is in use.
    Active,
    /// Its owner stopped it: its walls take no write until it is restored (ADR 0017, point 1).
    Stopped,
    /// Its delete is recorded and its walls' keys are being ended.
    Closing,
    /// Every key of its walls ended.
    Closed,
}

impl Standing {
    /// Where the product whose current facts are `facts` stands.
    ///
    /// # Errors
    /// `ProductUnknown` when the facts state no organization, so they are not a product's, or no state; `FactOutsideVersion` for a state
    /// the Product kind does not name.
    pub(super) fn of(facts: &BTreeMap<Uuid, FactValue>) -> Result<Self, Refusal> {
        match Stated::of(facts, ORGANIZATION) {
            Stated::Value(_organization) => {}
            Stated::Unstated => return Err(Refusal::ProductUnknown),
        }
        let state = match Stated::of(facts, STATE) {
            Stated::Value(state) => state,
            Stated::Unstated => return Err(Refusal::ProductUnknown),
        };
        if *state == State::Active.value()? {
            Ok(Self::Active)
        } else if *state == State::Stopped.value()? {
            Ok(Self::Stopped)
        } else if *state == State::Closing.value()? {
            Ok(Self::Closing)
        } else if *state == State::Closed.value()? {
            Ok(Self::Closed)
        } else {
            Err(Refusal::FactOutsideVersion)
        }
    }

    /// The Product kind's state this standing is.
    pub(super) const fn state(&self) -> State {
        match self {
            Self::Active => State::Active,
            Self::Stopped => State::Stopped,
            Self::Closing => State::Closing,
            Self::Closed => State::Closed,
        }
    }
}
