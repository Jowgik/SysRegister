//! Reads the links a kind declares.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;

/// The links of a kind that declares none, which a kind of a class that has no links holds.
static NO_LINKS: unit::links::Links = unit::links::Links::none();

impl WallKinds {
    /// The links the kind named `name` declares, as the version in force holds them (design.md 4.2: the wall writer expands the
    /// operation from the declaration version it holds): the kind's own for an entity, none for every other class of kind that a unit is
    /// started under.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a name no version of which is in force.
    pub fn links_of(&self, name: &str) -> Result<&unit::links::Links, Rule> {
        match self.in_force(name).ok_or(Rule::UnitOfNoKindInForce)? {
            Held::Entity(kind) => Ok(kind.body().links()),
            Held::Agent(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Ok(&NO_LINKS),
        }
    }
}
