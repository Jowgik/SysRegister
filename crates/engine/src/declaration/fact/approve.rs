//! The one check of an approval against its declaration.

use super::approval::Approval;
use super::declaration::FactDeclaration;
use crate::declaration::refusal::FactRefusal as Refusal;
use node::fact::Decision;

/// The one check of an approval: the decision, as a yes or no, against the declaration of the attribute it is stated under.
/// It is the declaration's, as the check of a fact is: the decision is the node atom's and names no declaration.
impl FactDeclaration {
    /// The approval of `decision` under this declaration's attribute, its yes or no checked against the declaration.
    ///
    /// # Errors
    /// The declaration's refusal: `ValueTypeMismatch` when the attribute is not declared as a yes or no, `FactNotAllowed`
    /// when the decision is outside its allowed values.
    pub fn approve(&self, decision: Decision) -> Result<Approval, Refusal> {
        Ok(Approval { fact: self.check(&decision.value())?, decision })
    }
}
