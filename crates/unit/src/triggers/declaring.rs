//! A trigger kind grown by the facts it declares.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::triggers::kind::Trigger;
use base::id::Uuid;

impl Trigger {
    /// The trigger kind with a fact of `attribute` among its facts, marked `mark`: every fact is declared sensitive or not.
    ///
    /// # Errors
    /// `AttributeRepeated` when the kind describes it already.
    pub fn with(mut self, attribute: Uuid, mark: Sensitivity) -> Result<Self, Refusal> {
        if self.attributes.contains_key(&attribute) {
            return Err(Refusal::AttributeRepeated);
        }
        let _none_before = self.attributes.insert(attribute, mark);
        Ok(self)
    }
}
