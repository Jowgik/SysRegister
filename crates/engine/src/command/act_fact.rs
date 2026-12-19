//! The facts an act states of its own parts.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeSet;

/// What a fact states about a trigger, an action or a transaction: an attribute and its value. Each is written once with the
/// unit it describes, so it has no stance: a retraction is of a unit that has versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActFact {
    pub(super) attribute: Uuid,
    pub(super) value: FactValue,
}

impl ActFact {
    /// A fact asked of a trigger, an action or a transaction; the writer holds it to the wall's declaration of its attribute.
    #[must_use]
    pub const fn new(attribute: Uuid, value: FactValue) -> Self {
        Self { attribute, value }
    }

    /// The attribute the fact names.
    pub(crate) const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// The value it states.
    pub(crate) const fn value(&self) -> &FactValue {
        &self.value
    }
}

/// The facts a trigger, an action or a transaction states (founder-rulings.md#atoms-and-units: "state and facts are also
/// required."): either it states none, by its own case, or it states a first fact and the rest (`Listed`). The order stated is a
/// fact of the command's hash and of its stored form, and an attribute stated twice is refused where it is judged, so the facts
/// are held in order, with the attributes they state keyed beside them by the same owner; no empty list stands for "not given",
/// `stated` is the one read of them in order and `states` the one keyed read of an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActFacts {
    /// No fact is stated.
    Unstated,
    /// These facts are stated, in the order stated.
    Stated(Listed),
}

/// Facts stated, at least one: the first, then the rest, in the order stated, and the attributes they state, keyed. The one owner
/// of both, made only by `ActFacts::with`, so the key set is always the attributes of the facts held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub(super) first: ActFact,
    pub(super) rest: Vec<ActFact>,
    attributes: BTreeSet<Uuid>,
}

/// The facts stated, in the order given: each added by `ActFacts::with`, the one door that keeps the attributes keyed beside them, so a
/// caller outside the crate (a reader of a stored move) builds them through it too.
impl FromIterator<ActFact> for ActFacts {
    fn from_iter<I: IntoIterator<Item = ActFact>>(facts: I) -> Self {
        facts.into_iter().fold(Self::Unstated, Self::with)
    }
}

impl ActFacts {
    /// These facts and one more.
    #[must_use]
    pub(crate) fn with(self, fact: ActFact) -> Self {
        match self {
            Self::Unstated => Self::Stated(Listed { attributes: BTreeSet::from([fact.attribute()]), first: fact, rest: Vec::new() }),
            Self::Stated(mut listed) => {
                let _new = listed.attributes.insert(fact.attribute());
                listed.rest.push(fact);
                Self::Stated(listed)
            }
        }
    }

    /// Whether a fact of `attribute` is stated: the one door of that question, one keyed read of the attributes the facts state.
    pub(crate) fn states(&self, attribute: Uuid) -> bool {
        match self {
            Self::Unstated => false,
            Self::Stated(listed) => listed.attributes.contains(&attribute),
        }
    }

    /// The facts stated, in the order stated; none for `Unstated`.
    pub(crate) fn stated(&self) -> std::iter::Chain<std::slice::Iter<'_, ActFact>, std::slice::Iter<'_, ActFact>> {
        match self {
            Self::Unstated => [].iter().chain(&[]),
            Self::Stated(listed) => std::slice::from_ref(&listed.first).iter().chain(&listed.rest),
        }
    }
}
