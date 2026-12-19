//! The rules a kind declares, as held.

use crate::rules::over::Over;
use base::codec::Part;
use operators::rule::Rule;
use std::collections::BTreeSet;

/// The rules a kind declares, each held once, in the order declared, their own bytes (`put`, the one codec of a rule) held
/// beside them so a repeat is found by a keyed read, never a search. The rules are judged and written in the order declared,
/// so the first rule that does not hold is the first declared. The one owner of a kind's rules: its declaring, its judging
/// and its bytes are its methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    pub(super) over: Over,
    pub(super) held: Vec<Rule>,
    pub(super) keys: BTreeSet<Vec<u8>>,
}

impl Rules {
    /// No rule yet, of rules over `over`.
    #[must_use]
    pub const fn none(over: Over) -> Self {
        Self { over, held: Vec::new(), keys: BTreeSet::new() }
    }

    /// Whether `rule` is held: one keyed read.
    #[must_use]
    pub fn holds(&self, rule: &Rule) -> bool {
        let mut key = Vec::new();
        rule.put(&mut key);
        self.keys.contains(&key)
    }

    /// Whether every rule held here is held by `other`.
    #[must_use]
    pub fn within(&self, other: &Self) -> bool {
        self.keys.is_subset(&other.keys)
    }

    /// The rules, in the order declared.
    pub fn each(&self) -> impl Iterator<Item = &Rule> {
        self.held.iter()
    }
}
