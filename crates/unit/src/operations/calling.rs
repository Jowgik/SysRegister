//! A call of an operation kind that calls no other.

use crate::operations::arguments::Arguments;
use crate::operations::chain::Chain;
use crate::operations::kind::Operation;
use crate::operations::part::Part;
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;

impl Operation {
    /// A call with no unit argument: `call_with` of none, so an operation with a unit parameter is refused it as `ArgumentMissing`.
    ///
    /// # Errors
    /// As `call_with`.
    pub fn call(&self, arguments: &[(&str, FactValue)]) -> Result<Vec<Part>, Refusal> {
        self.call_with(arguments, &[])
    }

    /// A call with one argument for each fact parameter and one unit's id for each unit parameter, expanded to its parts by the one
    /// expansion (`Chain::call`), of a kind that stands alone: no wall is given to read another kind from.
    ///
    /// # Errors
    /// As `Chain::call`; as `Chain::of`, `CalledNotHeld` for a kind that calls another among it.
    pub fn call_with(&self, arguments: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Result<Vec<Part>, Refusal> {
        Ok(Chain::of(self, |_name| None)?.call(&Arguments::of(arguments, units))?.into_parts())
    }
}
