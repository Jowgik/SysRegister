//! Says how an act carries a kind version.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::declaring::Declaring;
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;

/// How the version is carried: by the project's declaring act, which carries no other act, by a wall's move, which carries the
/// project's declaring act as its wall sealed it, or by a wall's move to a version it declared as its own project, which carries no
/// other wall's act because the wall holds the version itself (design.md 4.7: "each wall verifies alone").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The project declares the version.
    Declared,
    /// A wall moves to the version, carrying the act that declared it.
    Moved,
    /// A wall that is its own project moves to a version it declared: its own record holds the version, so it carries no
    /// declaring act of another wall.
    MovedOwn,
}

impl Source {
    /// The source an act's number and the declaring act it states make: a move of another project's version states one, and a move
    /// of the wall's own version or a project's declaring act states none. A move whose declaring act is not bytes or does not read as
    /// one is `BodyMalformed`, as is a declaring act that states one.
    pub(super) fn of(act: Act, stated: Option<&FactValue>) -> Result<(Self, Option<Declaring>), Rule> {
        match (act, stated) {
            (Act::Declared, None) => Ok((Self::Declared, None)),
            (Act::Declared, Some(_unexpected)) => Err(Rule::BodyMalformed),
            (Act::Moved, None) => Ok((Self::MovedOwn, None)),
            (Act::Moved, Some(stated)) => Ok((Self::Moved, Some(Declaring::decode(stated.bytes_or(Rule::BodyMalformed)?)?))),
        }
    }

    /// The act's number case.
    pub(super) const fn act(&self) -> Act {
        match self {
            Self::Declared => Act::Declared,
            Self::Moved | Self::MovedOwn => Act::Moved,
        }
    }
}
