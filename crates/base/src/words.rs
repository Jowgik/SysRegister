//! The words of a refusal: what it says to a developer and the next step, written beside the code it belongs to, in the file of the
//! enum that defines the code (`Refusal::words` of each enum, one match with no catch-all arm, so a code added without its words is a
//! build error). One home for each code: a refusal that passes a lower unit's refusal up shows that unit's words, never a copy.

/// What a refusal says and what to do next, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    says: &'static str,
    next: &'static str,
}

impl Words {
    /// The words of a refusal: what it says, then the next step.
    #[must_use]
    pub const fn new(says: &'static str, next: &'static str) -> Self {
        Self { says, next }
    }

    /// What the refusal says.
    #[must_use]
    pub const fn says(&self) -> &'static str {
        self.says
    }

    /// What the developer does next.
    #[must_use]
    pub const fn next(&self) -> &'static str {
        self.next
    }
}

/// Whose words a refusal shows: its own, or the lower unit's whose refusal it passes up whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// The enum's own words, beside its own code.
    Own(Words),
    /// A refusal of a lower unit passed up whole: its words are written beside its own code, in that unit.
    Passed,
}
