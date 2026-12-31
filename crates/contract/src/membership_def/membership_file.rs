//! Is the membership part of a kind as the file writes it.

use serde::Deserialize;
use unit::membership::{Count, Direction};
use unit::refusal::Refusal;

/// How many, on one side of one pair of states, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CountWord {
    /// Any number. Written with braces, because serde reads a unit case of a tagged enum past any field beside its tag, whatever
    /// `deny_unknown_fields` says.
    Any {},
    /// At least this many.
    AtLeast { n: usize },
    /// At most this many.
    AtMost { n: usize },
    /// Between the two, both included.
    Between { low: usize, high: usize },
}

impl CountWord {
    /// The engine's count.
    ///
    /// # Errors
    /// `CountImpossible` for a `between` whose low is above its high.
    pub(super) fn count(&self) -> Result<Count, Refusal> {
        match self {
            Self::Any {} => Ok(Count::any()),
            Self::AtLeast { n } => Ok(Count::at_least(*n)),
            Self::AtMost { n } => Ok(Count::at_most(*n)),
            Self::Between { low, high } => Count::between(*low, *high),
        }
    }
}

/// Whether two members may be together in more than one node, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairsWord {
    /// A pair may share any number of nodes.
    Any,
    /// A pair joins once.
    Once,
}

/// Whether two nodes may hold the same members, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuplicatesWord {
    /// Two nodes may hold one member set.
    Allowed,
    /// No two nodes hold one member set.
    Refused,
}

/// How the nodes give direction, as the file writes it: `"flat"`, or `{"nested": "<the inner node's kind>"}`. It is serde's reading of
/// the engine's one type (`remote`), not a type of its own: the read makes `unit::membership::Direction` itself, and a case the engine's
/// type adds or changes is a build error here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(remote = "Direction", rename_all = "snake_case")]
pub enum DirectionWord {
    /// Every member of a node is alike.
    Flat,
    /// The special member sits in the outer node, the rest in a node of the named kind nested inside it.
    Nested(String),
}

/// The rule for one pair of a node state and a member state, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairFile {
    pub(super) node_state: String,
    pub(super) member_state: String,
    pub(super) per_node: CountWord,
    pub(super) per_member: CountWord,
}

/// The membership part of a kind, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MembershipFile {
    pub(super) node_states: Vec<String>,
    pub(super) member_states: Vec<String>,
    member_kinds: Vec<String>,
    pub(super) counts: Vec<PairFile>,
    pub(super) pairs: PairsWord,
    pub(super) duplicates: DuplicatesWord,
    #[serde(with = "DirectionWord")]
    pub(super) direction: Direction,
}

impl MembershipFile {
    /// The kind's node states, by name, in the order the file lists them.
    #[must_use]
    pub fn node_states(&self) -> &[String] {
        &self.node_states
    }

    /// The kind's member kinds, by name, in the order the file lists them.
    #[must_use]
    pub fn member_kinds(&self) -> &[String] {
        &self.member_kinds
    }
}
