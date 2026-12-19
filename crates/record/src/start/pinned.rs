//! A kind named at one of its versions.

use crate::refusal::Refusal;
use base::leaf::Field;
use base::text;

/// A kind named at one of its versions: the name and the version every holder of one keeps (a unit's start, a unit, a kind
/// version, a mod, a caused trigger's call), each through its one parser here, so no holder writes the pair or its check again.
/// The atom holds the pair as text and a number and reads no kind by it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pinned {
    pub(super) name: String,
    pub(super) version: i64,
}

impl Pinned {
    /// The kind named `name` at `version`: the name through the one parser of a text column, the version through the one parser
    /// of a version (`crate::version::parse`).
    ///
    /// # Errors
    /// The abstract unit's refusal of the name (`base::text::named`); `VersionBelowOne`.
    pub fn of(name: &str, version: i64) -> Result<Self, Refusal> {
        Ok(Self { name: text::named(name)?, version: crate::version::parse(version)? })
    }

    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The kind's version.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The two fields a leaf holds for a kind, in their one order: the name, then the version. Every unit's leaf that covers its
    /// kind (design.md 4.7: "a unit's hash covers the kind and version it holds") names these and no other pair.
    #[must_use]
    pub fn fields(&self) -> [Field<'_>; 2] {
        [Field::Text(self.name.as_str().into()), Field::Int(self.version)]
    }
}
