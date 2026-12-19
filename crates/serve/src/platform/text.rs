//! The making of a fact's value from outside text.

use base::fact::FactValue;
use contract::refusal::Refusal;

/// Outside text (an account, a name) as a fact's value.
pub(super) fn text(words: &str) -> Result<FactValue, Refusal> {
    Ok(FactValue::text(words)?)
}
