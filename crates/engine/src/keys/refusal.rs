//! What an act's erasure is refused with: the code and its words alone, so the cause that carries it names no key service.

/// Why an act's erasure is refused (ADR 0012 step 2), the cause its refused transaction records: one variant and one code each.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum EraseRefusal {
    /// The act erases a fact no kind in force marks sensitive: only a sensitive value is sealed under a key of its own, so the act
    /// is refused whole and destroys no key. The act's code beside `Refusal::EraseNotSensitive` (JG813), the code of a caller's
    /// erasure made outside an act.
    NotSensitive,
}

base::coded! {
    EraseRefusal passes []
    NotSensitive = base::Code::NotSensitive,
}

impl EraseRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> crate::words::Said {
        match self {
            Self::NotSensitive => crate::words::Said::Own(crate::words::Words::new("The act erases a fact that no kind in force marks sensitive; only a sensitive value has a key of its own to destroy.", "Erase only the facts the unit's kind marks sensitive.")),
        }
    }
}
