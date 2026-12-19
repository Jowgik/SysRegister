//! The links of a kind, as held.

use crate::links::link::Link;
use std::collections::BTreeMap;

/// The links of a kind: none, or each under its field name, so whether a field is declared is one keyed read. A case, never an empty
/// map: a kind that declares none is `Undeclared`, so one set of links has one set of bytes. Grown only by `with` and `with_state`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Links {
    /// The kind declares no link.
    Undeclared,
    /// The kind declares these links, at least one.
    Declared(BTreeMap<String, Link>),
}

impl Links {
    /// A kind that declares no link: the case every kind is until it declares one.
    #[must_use]
    pub const fn none() -> Self {
        Self::Undeclared
    }

    /// The links the kind declares, when it declares any.
    pub(super) const fn declared(&self) -> Option<&BTreeMap<String, Link>> {
        match self {
            Self::Undeclared => None,
            Self::Declared(links) => Some(links),
        }
    }

    /// The link the field `field` declares: one keyed read.
    #[must_use]
    pub fn of(&self, field: &str) -> Option<&Link> {
        self.declared().and_then(|links| links.get(field))
    }

    /// Every link, each with its field name, in the order of the names.
    pub fn each(&self) -> impl Iterator<Item = (&str, &Link)> + '_ {
        self.declared().into_iter().flat_map(|links| links.iter().map(|(field, link)| (field.as_str(), link)))
    }

    /// Whether the kind declares no link.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        matches!(self, Self::Undeclared)
    }
}
