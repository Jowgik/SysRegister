//! Turns a name of one project into its id.

use crate::definitions::{Fault, Refused};
use base::id::{self, Uuid};
use base::leaf::Field;
use std::collections::BTreeSet;

/// What the engine's derivation is seeded with, so no other derivation of an id gives an attribute's.
const SEED: &str = "fact name of a project";

/// What the derivation of a measure's id is seeded with, so it is no attribute's and no attribute's is a measure's.
const MEASURE_SEED: &str = "measure name of a project";

/// The longest a fact's or a measure's name may be, in characters.
const LONGEST: usize = 64;

/// The fact names of one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    project: Uuid,
    /// What the derivation of an attribute is seeded with.
    seed: &'static str,
}

impl Names {
    /// The names of the project whose wall is `project`.
    #[must_use]
    pub const fn of(project: Uuid) -> Self {
        Self { project, seed: SEED }
    }

    /// The project.
    #[must_use]
    pub const fn project(&self) -> Uuid {
        self.project
    }

    /// Whether `name` is a fact name: 1 to 64 characters, each a lowercase ASCII letter, a digit or an underscore, the first a letter.
    fn is_name(name: &str) -> bool {
        let mut characters = name.chars();
        let first_is_letter = characters.next().is_some_and(|first| first.is_ascii_lowercase());
        first_is_letter && name.chars().count() <= LONGEST && characters.all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '_')
    }

    /// The attribute id of the fact named `name` in this project: the same name always gives the same id.
    ///
    /// # Errors
    /// `FactNameMalformed` for a name that is not a fact name; the abstract unit's refusal of the derivation.
    pub fn attribute(&self, name: &str) -> Result<Uuid, Refused> {
        if !Self::is_name(name) {
            return Err(Refused::new(Fault::FactNameMalformed, 0, name));
        }
        id::derived(self.seed, &[Field::Id(self.project), Field::Text(name.into())], 0).map_err(|refusal| Refused::new(Fault::Unit(refusal), 0, name))
    }

    /// Whether `name` is a measure name, a currency as a developer writes it: 1 to 64 characters, each an uppercase ASCII letter, a digit
    /// or an underscore, the first a letter, as `KRW` or `USD`. A fact's name is lowercase, so the two never meet.
    fn is_measure_name(name: &str) -> bool {
        let mut characters = name.chars();
        let first_is_letter = characters.next().is_some_and(|first| first.is_ascii_uppercase());
        first_is_letter && name.chars().count() <= LONGEST && characters.all(|each| each.is_ascii_uppercase() || each.is_ascii_digit() || each == '_')
    }

    /// The measure id of the measure named `name` in this project: the same name always gives the same id, made by the one derivation
    /// of an id (`base::id::derived`) under a seed of its own, so no measure's id is a fact's.
    ///
    /// # Errors
    /// `MeasureNameMalformed` for a name that is not a measure name; the abstract unit's refusal of the derivation.
    pub fn measure(&self, name: &str) -> Result<Uuid, Refused> {
        if !Self::is_measure_name(name) {
            return Err(Refused::new(Fault::MeasureNameMalformed, 0, name));
        }
        id::derived(MEASURE_SEED, &[Field::Id(self.project), Field::Text(name.into())], 0).map_err(|refusal| Refused::new(Fault::Unit(refusal), 0, name))
    }

    /// The attribute id of the fact named `name`, which the project declares: `standing` are the attributes its declarations hold.
    ///
    /// # Errors
    /// `FactNameUnknown` for a name whose id the project does not declare; as `attribute`.
    pub fn resolve(&self, name: &str, standing: &BTreeSet<Uuid>) -> Result<Uuid, Refused> {
        let attribute = self.attribute(name)?;
        if standing.contains(&attribute) { Ok(attribute) } else { Err(Refused::new(Fault::FactNameUnknown, 0, name)) }
    }
}
