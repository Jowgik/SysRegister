//! What a deciding act decided.

use crate::refusal::Refusal;
use base::fact::FactValue;

/// What a deciding act decided (founder-rulings.md#atoms-and-units, "is it not?"; founder-rulings.md#transaction, answer
/// 2: "an approval is a fact of that node").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// The act is approved.
    Approved,
    /// The act is rejected.
    Rejected,
}

// Each decision's number, as a stored command holds it: given once, read back by `from_number`, one match.
base::numbered!(Decision, number, Refusal::DecisionUnknown | SentDecisionUnknown, Approved = 1, Rejected = 2);

impl Decision {
    /// The decision as the value its approval's fact holds: a yes for an approval, a no for a rejection.
    #[must_use]
    pub const fn value(&self) -> FactValue {
        FactValue::yes_no(match self {
            Self::Approved => true,
            Self::Rejected => false,
        })
    }
}
