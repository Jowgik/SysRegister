//! A change built fact by fact.

use crate::command::changing::Changing;
use crate::command::fact_ask::FactAsk;

impl Changing {
    /// The change states or takes back this fact.
    #[must_use]
    pub fn stating(mut self, fact: FactAsk) -> Self {
        self.facts.push(fact);
        self
    }
}
