//! Shapes a grant from its row.

use super::answers::{ClauseAnswer, GrantAnswer};
use crate::kinds::RuleAnswer;
use base::mark::Read as Marked;
use contract::whole::operation_word;
use engine::grant::{Clause, Row};

impl ClauseAnswer {
    /// The clause `clause`.
    fn of(clause: &Clause) -> Self {
        let named = |word: &str| Self { clause: String::from(word), kind: None, fields: Vec::new(), rule: None, measure: None, at_most: None };
        match clause {
            Clause::Kind(name) => Self { kind: Some(name.clone()), ..named("kind") },
            Clause::Fields(attributes) => Self { fields: attributes.iter().map(ToString::to_string).collect(), ..named("fields") },
            Clause::Holds(rule) => Self { rule: Some(RuleAnswer::of(rule)), ..named("holds") },
            Clause::Moves { measure, at_most } => Self { measure: Some(measure.to_string()), at_most: Some(*at_most), ..named("moves") },
        }
    }
}

impl GrantAnswer {
    /// The grant of the row `row`.
    #[must_use]
    pub fn of(row: &Row<Marked>) -> Self {
        let scope: Vec<ClauseAnswer> = row.scope().clauses().map(ClauseAnswer::of).collect();
        Self { grant: row.node().to_string(), operation: String::from(operation_word(&row.operation())), open: scope.is_empty(), scope }
    }
}
