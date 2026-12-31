//! A step that calls another operation kind.

use crate::refusal::Refusal;
use base::text::named;
use std::collections::BTreeMap;

/// A step that calls another operation kind (ADR 0018): the kind's name, expanded from the version the wall holds, and where each of
/// its arguments comes from: a parameter of the operation the step is in, or a field of the item an `each` stands on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nested {
    operation: String,
    arguments: BTreeMap<String, String>,
}

impl Nested {
    /// The call of the operation kind `operation`, each argument the name of a parameter of that kind with the name it is read from.
    ///
    /// # Errors
    /// `ArgumentUnknown` for a parameter given twice; the abstract unit's refusal of a name a text column does not hold.
    pub fn of(operation: &str, arguments: &[(&str, &str)]) -> Result<Self, Refusal> {
        let mut mapped = BTreeMap::new();
        for (parameter, source) in arguments {
            if mapped.insert(named(parameter)?, named(source)?).is_some() {
                return Err(Refusal::ArgumentUnknown);
            }
        }
        Ok(Self { operation: named(operation)?, arguments: mapped })
    }

    /// The name of the operation kind called.
    #[must_use]
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// Each argument, by the called kind's parameter, with the name it is read from.
    #[must_use]
    pub const fn arguments(&self) -> &BTreeMap<String, String> {
        &self.arguments
    }
}
