//! One step of an expansion, with whether and how often it runs.

use crate::operations::bound::Bound;
use crate::operations::nested::Nested;
use crate::refusal::Refusal;
use base::text::named;

/// What a step does when it runs: a unit primitive bound to its parts, or a call of another operation kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    /// A unit primitive.
    Primitive(Bound),
    /// A call of another operation kind of the wall.
    Call(Nested),
}

/// A step that runs at most once where it stands. A guard names an optional parameter and nothing else, so no guard can compare a
/// value: a comparison is a rule's, which only refuses (ADR 0018; design.md 4.3).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Once {
    /// The step always runs.
    Always(Action),
    /// The step runs only when the call gives the optional parameter `parameter`.
    When {
        /// The optional parameter.
        parameter: String,
        /// What the step does.
        action: Action,
    },
}

/// One step of an operation kind's expansion. An `each` holds steps that run once, never another `each`, so its length is the list's
/// and no step repeats a repetition by its type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// A step that runs at most once.
    Once(Once),
    /// The steps `steps`, in order, once for each item of the list parameter `list`, in the order of the list.
    Each {
        /// The list parameter.
        list: String,
        /// The steps of one item, which read the item's fields by their names.
        steps: Vec<Once>,
    },
}

impl Once {
    /// A step that runs only when the call gives the optional parameter `parameter`.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn when(parameter: &str, action: Action) -> Result<Self, Refusal> {
        Ok(Self::When { parameter: named(parameter)?, action })
    }

    /// What the step does when it runs.
    #[must_use]
    pub const fn action(&self) -> &Action {
        match self {
            Self::Always(action) | Self::When { action, .. } => action,
        }
    }
}

impl Step {
    /// The steps `steps` once for each item of the list parameter `list`.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn each(list: &str, steps: Vec<Once>) -> Result<Self, Refusal> {
        Ok(Self::Each { list: named(list)?, steps })
    }

    /// The steps that run where this step stands, each once or once an item: the step itself, or those of an `each`.
    #[must_use]
    pub fn inner(&self) -> &[Once] {
        match self {
            Self::Once(once) => std::slice::from_ref(once),
            Self::Each { steps, .. } => steps,
        }
    }
}

/// A primitive that always runs: every step of an operation kind declared before ADR 0018 is one.
impl From<Bound> for Step {
    fn from(bound: Bound) -> Self {
        Self::Once(Once::Always(Action::Primitive(bound)))
    }
}
