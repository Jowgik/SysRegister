//! What an act is refused with for the end of a kind: the codes and their words alone, so the cause that carries one names no kind.

use crate::words::{Said, Words};

/// Why an act is refused for the end of a kind (design.md 4.7), one variant and one code each.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum EndRefusal {
    /// The act starts or changes a unit of a kind that is retired, calls an operation kind that is, or takes a step of a retired kind's
    /// end: its units and their history stay readable, and nothing of them changes. The refusal names each with its kind and the day the
    /// kind retired (`suggest::Breaks::KindRetired`).
    KindRetired,
    /// The act deprecates a kind that is deprecated already: its end is moved by an act that states the new end.
    KindDeprecated,
    /// The act moves the end of a kind that has none, or puts back a kind that was never left out.
    KindNotDeprecated,
    /// The end the act states is not after the act's own time: a record never says a kind ended before the act that ended it.
    KindEndPassed,
}

base::coded! {
    EndRefusal passes []
    KindRetired = base::Code::KindRetired,
    KindDeprecated = base::Code::KindDeprecated,
    KindNotDeprecated = base::Code::KindNotDeprecated,
    KindEndPassed = base::Code::KindEndPassed,
}

impl EndRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::KindRetired => Said::Own(Words::new("The act starts or changes a unit of a kind that is retired in this organization.", "Use a kind in force. The retired kind's units and their history stay readable.")),
            Self::KindDeprecated => Said::Own(Words::new("The kind is deprecated already in this organization.", "Move its end with an act that states the new end, or put the kind back.")),
            Self::KindNotDeprecated => Said::Own(Words::new("The kind has no end to move or take back: it is not deprecated in this organization.", "Deprecate the kind first, by a deploy that leaves it out of the definitions.")),
            Self::KindEndPassed => Said::Own(Words::new("The end stated for the kind is not after the time of the act.", "State an end that is still to come.")),
        }
    }
}
