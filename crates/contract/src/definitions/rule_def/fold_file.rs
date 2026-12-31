//! A fold over the members a filter takes, as the file writes it.

use crate::definitions::rule_def::filter_file::FilterFile;
use crate::operation_def::TypeWord;
use operators::rule::Fold;
use serde::Deserialize;

/// Which fold over the members' facts, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoldWord {
    /// The sum of the facts.
    Sum,
    /// The lowest of the facts.
    Minimum,
    /// The highest of the facts.
    Maximum,
    /// How many different values the facts hold.
    Distinct,
}

impl FoldWord {
    /// The engine's fold.
    pub(super) const fn fold(&self) -> Fold {
        match self {
            Self::Sum => Fold::Sum,
            Self::Minimum => Fold::Minimum,
            Self::Maximum => Fold::Maximum,
            Self::Distinct => Fold::Distinct,
        }
    }
}

/// One fold over the members a filter takes, as the file writes it: the fold, the members' fact, its type and the filter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoldFile {
    pub(super) function: FoldWord,
    pub(super) attribute: String,
    #[serde(rename = "type")]
    pub(super) kind: TypeWord,
    pub(super) filter: FilterFile,
}
