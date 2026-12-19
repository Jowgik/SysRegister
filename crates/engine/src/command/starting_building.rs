//! A start built fact by fact.

use crate::command::fact_ask::FactAsk;
use crate::command::starting::Starting;

impl Starting {
    /// The start states this fact.
    #[must_use]
    pub fn stating(mut self, fact: FactAsk) -> Self {
        self.facts.push(fact);
        self
    }
}
