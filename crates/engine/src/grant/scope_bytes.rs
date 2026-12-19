//! A scope as its stored bytes.

use crate::grant::clause::Clause;
use crate::grant::scope::Clauses;
use base::codec::{Part as _, Put, Take};
use std::collections::BTreeSet;
use unit::refusal::Refusal as UnitKindRefusal;

// The case of a clause as its stored bytes number it: the one table of the numbers, read by `Clauses::encode` and `Clauses::decode`.
base::numbered!(data Clause, number, ClauseCase, UnitKindRefusal::BodyMalformed, Clause::Kind(_) = 1 as Kind, Clause::Fields(_) = 2 as Fields, Clause::Holds(_) = 3 as Holds, Clause::Moves { .. } = 4 as Moves);

impl Clauses {
    /// The scope as the bytes its grant row and its stored command hold (`base::codec`): a count, then each clause as a case number
    /// and its parts.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.count(self.clauses().count());
        for clause in self.clauses() {
            out.number(clause.number());
            match clause {
                Clause::Kind(name) => out.text(name),
                Clause::Fields(attributes) => {
                    out.count(attributes.len());
                    for attribute in attributes {
                        out.id(*attribute);
                    }
                }
                Clause::Holds(rule) => rule.put(&mut out),
                Clause::Moves { measure, at_most } => {
                    out.id(*measure);
                    out.number(*at_most);
                }
            }
        }
        out
    }

    /// The scope read back from its bytes.
    ///
    /// # Errors
    /// The kind unit's `BodyMalformed` for bytes cut short, with more than they should hold, or with a case number that names no clause.
    pub fn decode(bytes: &[u8]) -> Result<Self, unit::refusal::Refusal> {
        let mut input = bytes;
        let mut scope = Self::open();
        for _each in 0..input.count()? {
            scope = scope.within(match ClauseCase::from_number(input.number()?)? {
                ClauseCase::Kind => Clause::Kind(input.text()?.to_owned()),
                ClauseCase::Fields => {
                    let mut attributes = BTreeSet::new();
                    for _attribute in 0..input.count()? {
                        let _new = attributes.insert(input.id()?);
                    }
                    Clause::Fields(attributes)
                }
                ClauseCase::Holds => Clause::Holds(operators::rule::Rule::take(&mut input)?),
                ClauseCase::Moves => Clause::Moves { measure: input.id()?, at_most: input.number()? },
            });
        }
        input.end()?;
        Ok(scope)
    }
}
