//! An erasure on the wire.

use crate::body::refusal::Refusal;
use crate::command::erasing::Erasing;
use crate::refusal::Refusal as EngineRefusal;
use base::id;
use serde::Deserialize;

/// An erasure: the unit and the facts whose values' keys are destroyed once the act is in the record, at least one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErasureBody {
    unit: String,
    facts: Vec<String>,
    /// The developer's confirmations for the dangerous erasure (founder, 2026-12-29: "erase must occur as a dangerous operation
    /// and must fill up some checkboxes"). Absent in a body of an earlier contract, which is refused as no erasure of today's.
    confirmations: Option<Vec<String>>,
}

impl ErasureBody {
    /// The erasures a body lists, as its command holds them: a body of a contract before 15 has no list (ADR 0012 step 2). The one
    /// reading of the list, for the parse of a body whole and for a reader that asks a stored body for its erasures alone.
    ///
    /// # Errors
    /// A stored body (`replayed`) is read as it was written, without today's confirmations (`erasure_replayed`); a live body needs
    /// them (`erasure`).
    ///
    /// # Errors
    /// As `erasure` or `erasure_replayed`, for the first erasure refused.
    pub(super) fn listed(erasures: Option<&[Self]>, replayed: bool) -> Result<Erasing, EngineRefusal> {
        match erasures {
            None => Ok(Erasing::Unlisted),
            Some(erasures) => Ok(Erasing::Listed(
                erasures.iter().map(|each| if replayed { each.erasure_replayed() } else { each.erasure() }).collect::<Result<Vec<_>, _>>()?,
            )),
        }
    }

    /// The erasure, through the key service's one maker of an erasure, which takes its first fact apart from the rest.
    ///
    /// # Errors
    /// `ErasureNamesNoFact` for an erasure that names no fact; the abstract unit's refusal of an id.
    pub(super) fn erasure(&self) -> Result<crate::keys::Erasure, EngineRefusal> {
        self.erasure_checked(true)
    }

    /// The erasure of a body stored before confirmations were required: its unit and facts are kept, and its missing or blank
    /// confirmations do not refuse a historical act being replayed.
    ///
    /// # Errors
    /// `ErasureNamesNoFact` for an erasure that names no fact; the abstract unit's refusal of an id.
    pub fn erasure_replayed(&self) -> Result<crate::keys::Erasure, EngineRefusal> {
        self.erasure_checked(false)
    }

    fn erasure_checked(&self, confirmations_required: bool) -> Result<crate::keys::Erasure, EngineRefusal> {
        let (first, rest) = self.facts.split_first().ok_or(Refusal::ErasureNamesNoFact)?;
        if confirmations_required {
            let confirmations = self.confirmations.as_deref().ok_or(Refusal::EraseConfirmationsMissing)?;
            if confirmations.is_empty() || confirmations.iter().any(|given| base::blank::is_blank(given)) {
                return Err(Refusal::EraseConfirmationsMissing.into());
            }
        }
        let rest = rest.iter().map(|fact| id::parse(fact)).collect::<Result<Vec<_>, _>>()?;
        Ok(crate::keys::Erasure::of(id::parse(&self.unit)?, id::parse(first)?, rest))
    }
}

#[cfg(test)]
mod tests {
    use super::ErasureBody;
    use crate::refusal::Refusal;
    use support::failure::Failure;

    #[test]
    fn enforced_an_erasure_carries_the_developers_confirmations_or_is_refused() -> Result<(), Failure> {
        let without: ErasureBody = serde_json::from_str(r#"{"unit":"u","facts":["f"]}"#).map_err(|_wrong| Failure::missing("an erasure body without confirmations", &"shape"))?;
        match without.erasure() {
            Err(Refusal::Body(crate::body::refusal::Refusal::EraseConfirmationsMissing)) => {}
            other => return Err(Failure::unrefused(&crate::body::refusal::Refusal::EraseConfirmationsMissing, &other)),
        }
        let empty: ErasureBody = serde_json::from_str(r#"{"unit":"u","facts":["f"],"confirmations":[]}"#).map_err(|_wrong| Failure::missing("an erasure body with no confirmation", &"shape"))?;
        match empty.erasure() {
            Err(Refusal::Body(crate::body::refusal::Refusal::EraseConfirmationsMissing)) => {}
            other => return Err(Failure::unrefused(&crate::body::refusal::Refusal::EraseConfirmationsMissing, &other)),
        }
        Ok(())
    }

    #[test]
    fn enforced_a_historical_erasure_without_confirmations_replays_as_written() -> Result<(), Failure> {
        let without: ErasureBody = serde_json::from_str(r#"{"unit":"u","facts":["f"]}"#).map_err(|_wrong| Failure::missing("a historical erasure body", &"shape"))?;
        let _replayed = without.erasure_replayed()?;
        Ok(())
    }

}
