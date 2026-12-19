//! The links of a kind grown by one it declares.

use crate::links::begins::Begins;
use crate::links::held::Links;
use crate::links::link::Link;
use crate::refusal::Refusal;
use base::fact::Need;
use std::collections::BTreeMap;

impl Links {
    /// The links with the field `field` linking to units of the kind `target` through nodes of the kind `through`, a start of the
    /// kind obliged to name one or not as `need` says.
    ///
    /// # Errors
    /// `LinkRepeated` when the field is declared already; the abstract unit's refusal of a name a text column does not hold.
    pub fn with(self, field: &str, target: &str, through: &str, need: Need) -> Result<Self, Refusal> {
        self.declare(field, target, through, Begins::Unnamed, need)
    }

    /// As `with`, the node a start begins for the link stating the state `state` of its kind.
    ///
    /// # Errors
    /// As `with`.
    pub fn with_state(self, field: &str, target: &str, through: &str, state: &str, need: Need) -> Result<Self, Refusal> {
        self.declare(field, target, through, Begins::In(base::text::named(state)?), need)
    }

    fn declare(self, field: &str, target: &str, through: &str, begins: Begins, need: Need) -> Result<Self, Refusal> {
        let link = Link { target: base::text::named(target)?, through: base::text::named(through)?, begins, need };
        let mut links = match self {
            Self::Undeclared => BTreeMap::new(),
            Self::Declared(links) => links,
        };
        if links.insert(base::text::named(field)?, link).is_some() {
            return Err(Refusal::LinkRepeated);
        }
        Ok(Self::Declared(links))
    }
}
