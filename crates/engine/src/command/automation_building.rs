//! An automation agent built grant by grant.

use crate::command::automation::Automation;
use crate::grant::Clauses;
use action::operation::Operation;

impl Automation {
    /// The automation agent holds the grant for `operation` from the founding act on.
    #[must_use]
    pub fn granting(self, operation: Operation) -> Self {
        self.granting_within(operation, Clauses::open())
    }

    /// The automation agent holds the grant for `operation` from the founding act on, within `scope`. A second call for the same
    /// operation replaces the scope of the first.
    #[must_use]
    pub fn granting_within(mut self, operation: Operation, scope: Clauses) -> Self {
        let _replaced = self.grants.insert(operation, scope);
        self
    }
}
