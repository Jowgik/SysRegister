//! What a caller gives a call.

use base::fact::FactValue;
use base::id::Uuid;

/// The values given by name: the call's own, or those of one item of a list. As the caller gave them, in the order given and held to no
/// declaration yet (`Chain::call` holds them to it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    facts: Vec<(String, FactValue)>,
    units: Vec<(String, Uuid)>,
}

impl Item {
    /// The fact values `facts` and the ids of existing units `units`, each by its name.
    #[must_use]
    pub fn of(facts: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Self {
        Self {
            facts: facts.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect(),
            units: units.iter().map(|(name, unit)| ((*name).to_owned(), *unit)).collect(),
        }
    }

    /// The fact values, each by its name.
    #[must_use]
    pub fn facts(&self) -> &[(String, FactValue)] {
        &self.facts
    }

    /// The existing units, each by its name.
    #[must_use]
    pub fn units(&self) -> &[(String, Uuid)] {
        &self.units
    }
}

/// Every argument of a call: the values given for its scalar and unit parameters, and the items given for each list parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    own: Item,
    lists: Vec<(String, Vec<Item>)>,
}

/// The arguments a group of values is, with no list.
impl From<Item> for Arguments {
    fn from(own: Item) -> Self {
        Self { own, lists: Vec::new() }
    }
}

impl Arguments {
    /// The arguments `facts` and `units`, with no list.
    #[must_use]
    pub fn of(facts: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Self {
        Self { own: Item::of(facts, units), lists: Vec::new() }
    }

    /// These arguments and the existing unit `unit` for the unit parameter `parameter`.
    #[must_use]
    pub fn with_unit(mut self, parameter: &str, unit: Uuid) -> Self {
        self.own.units.push((parameter.to_owned(), unit));
        self
    }

    /// These arguments and `items` for the list parameter `parameter`.
    #[must_use]
    pub fn listing(mut self, parameter: &str, items: Vec<Item>) -> Self {
        self.lists.push((parameter.to_owned(), items));
        self
    }

    /// The fact values, each by its parameter.
    #[must_use]
    pub fn facts(&self) -> &[(String, FactValue)] {
        &self.own.facts
    }

    /// The existing units, each by its parameter.
    #[must_use]
    pub fn units(&self) -> &[(String, Uuid)] {
        &self.own.units
    }

    /// The items of each list, by its parameter.
    #[must_use]
    pub fn lists(&self) -> &[(String, Vec<Item>)] {
        &self.lists
    }
}
