//! What an act came to, in the wire's one word for it.

/// What an act came to, as the wire names it: each word written once, for an act's reply and a read of an outcome alike.
#[derive(Debug, Clone)]
pub enum Came {
    Applied,
    Refused,
    Repeated,
    Unproven,
}

impl Came {
    pub(crate) const fn word(&self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Refused => "refused",
            Self::Repeated => "repeated",
            Self::Unproven => "unproven",
        }
    }
}
