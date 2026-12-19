//! The comparison a kind holds a unique fact by.

use crate::refusal::Refusal;
use crate::unique::fold_table::FoldTable;
use base::fact::FactValue;

/// The comparison a kind holds a unique fact by: exact, or ignoring case with a folding table pinned in the kind version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Comparison {
    /// The value's own bytes: two units hold one value when their values are equal.
    Exact,
    /// Two values are one when their folded forms are equal, by the table pinned with the version.
    IgnoringCase(FoldTable),
}

base::numbered!(data Comparison, number, ComparisonCase, Refusal::ComparisonUnknown, Comparison::Exact = 1 as Exact, Comparison::IgnoringCase(_) = 2 as IgnoringCase);

impl Comparison {
    /// The comparison exact, the default a unique fact names when it names none.
    #[must_use]
    pub const fn exact() -> Self {
        Self::Exact
    }

    /// The comparison ignoring case under the table this engine release ships last, which a new declaration pins.
    #[must_use]
    pub const fn ignoring_case() -> Self {
        Self::IgnoringCase(FoldTable::LATEST)
    }

    /// The comparison a declaration names, or none for a name that is no operator of the closed set.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "exact" => Some(Self::Exact),
            "ignoring_case" => Some(Self::ignoring_case()),
            other => {
                let _not_an_operator = other;
                None
            }
        }
    }

    /// The table this comparison folds by, when it ignores case.
    #[must_use]
    pub fn table(&self) -> Option<FoldTable> {
        match self {
            Self::Exact => None,
            Self::IgnoringCase(table) => Some(table.clone()),
        }
    }

    /// This comparison as the kind version holds the fact it compares: ignoring case folds by the table the version pins for the fact
    /// when that comparison ignores case, and by this comparison's own table when the version pins none; exact stays exact.
    #[must_use]
    pub fn under(self, pinned: Option<&Self>) -> Self {
        match (self, pinned) {
            (Self::IgnoringCase(_own), Some(Self::IgnoringCase(table))) => Self::IgnoringCase(table.clone()),
            (Self::IgnoringCase(own), Some(Self::Exact) | None) => Self::IgnoringCase(own),
            (Self::Exact, Some(Self::Exact | Self::IgnoringCase(_)) | None) => Self::Exact,
        }
    }

    /// Whether `value` holds `part` under this comparison, the `contains` operator of the closed set: the bytes `part` is compared by
    /// stand, in order and unbroken, within the bytes `value` is compared by. An empty part is held by every value.
    #[must_use]
    pub fn contains(&self, value: &FactValue, part: &FactValue) -> bool {
        let (whole, sought) = (self.compared(value), self.compared(part));
        let last = whole.len().saturating_sub(sought.len());
        (0..=last).any(|from| from.checked_add(sought.len()).and_then(|to| whole.get(from..to)) == Some(sought.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::Comparison;

    /// The declaration names the operators of the closed set, and no other name.
    #[test]
    fn correct_a_comparison_is_named_by_its_operator_and_no_other() -> Result<(), String> {
        let results = (Comparison::named("exact"), Comparison::named("ignoring_case"), Comparison::named("ignore_case"));
        if results == (Some(Comparison::Exact), Some(Comparison::ignoring_case()), None) {
            Ok(())
        } else {
            Err(format!("the operator names: got {results:?}"))
        }
    }
}
