//! The rules as the trailer of a kind's body.

use crate::refusal::Refusal;
use crate::rules::held::Rules;
use base::codec::{Part, Put, Take};
use operators::rule::Rule;

impl Rules {
    /// The rules as the trailer of a kind's body: their count, none included, then each rule, so a body always states its rules
    /// and no reader takes the end of the input for them.
    pub fn put(&self, out: &mut Vec<u8>) {
        out.count(self.held.len());
        for rule in &self.held {
            rule.put(out);
        }
    }

    /// The trailer of a body read back: its count, then that many rules, each passed to `take` (the kind's own door, so a stored
    /// rule is held to what a declared one is). A body with no trailer is malformed: the count is read as any number is.
    ///
    /// # Errors
    /// The codec's refusal of a missing count, or the refusal of a rule or of `take`.
    pub fn get<'a, T: Take<'a>>(input: &mut T, mut take: impl FnMut(Rule) -> Result<(), Refusal>) -> Result<(), Refusal> {
        let declared = input.count()?;
        for _each in 0..declared {
            take(Rule::take(input)?)?;
        }
        Ok(())
    }
}
