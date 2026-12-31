//! Says how an act carries a kind version.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::declaring::Declaring;
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;

/// The earlier version whose body a carried version restores: a rollback names it (design.md 4.7: "a rollback declares the earlier version's
/// body as the next version and moves the walls to it").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restores {
    /// None: the act is no rollback.
    Nothing,
    /// The version of this number.
    Version(i64),
}

/// How the version is carried: by the project's declaring act, which carries no other act, by a wall's move, which carries the
/// project's declaring act as its wall sealed it, or by a wall's move to a version it declared as its own project, which carries no
/// other wall's act because the wall holds the version itself (design.md 4.7: "each wall verifies alone"). A rollback is a declaration or a
/// move of its own case, which names the version restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The project declares the version.
    Declared,
    /// The project declares the version of this number again as its next version, carrying the act that declared it first.
    Redeclared(i64),
    /// A wall moves to the version, carrying the act that declared it.
    Moved,
    /// A wall moves to a version that restores the version of this number, carrying the act that declared it again.
    MovedBack(i64),
    /// A wall that is its own project moves to a version it declared: its own record holds the version, so it carries no
    /// declaring act of another wall.
    MovedOwn,
}

impl Source {
    /// The source an act's number, the declaring act it states and the version it restores make: a move of another project's version states a
    /// declaring act, and so does a rollback; a move of the wall's own version or a project's declaring act states none. A move whose
    /// declaring act is not bytes or does not read as one is `BodyMalformed`, as is a declaring act that states one and restores nothing, and
    /// an act that restores a version and states none.
    pub(super) fn of(act: Act, stated: Option<&FactValue>, restores: &Restores) -> Result<(Self, Option<Declaring>), Rule> {
        let source = match (act, stated, restores) {
            (Act::Declared, None, Restores::Nothing) => Self::Declared,
            (Act::Declared, Some(_), Restores::Version(version)) => Self::Redeclared(*version),
            (Act::Moved, None, Restores::Nothing) => Self::MovedOwn,
            (Act::Moved, Some(_), Restores::Nothing) => Self::Moved,
            (Act::Moved, Some(_), Restores::Version(version)) => Self::MovedBack(*version),
            (Act::Declared, Some(_), Restores::Nothing) | (Act::Declared | Act::Moved, None, Restores::Version(_)) => return Err(Rule::BodyMalformed),
        };
        let declaring = match stated {
            Some(stated) => Some(Declaring::decode(stated.bytes_or(Rule::BodyMalformed)?)?),
            None => None,
        };
        Ok((source, declaring))
    }

    /// The act's number case.
    pub(super) const fn act(&self) -> Act {
        match self {
            Self::Declared | Self::Redeclared(_) => Act::Declared,
            Self::Moved | Self::MovedBack(_) | Self::MovedOwn => Act::Moved,
        }
    }

    /// The version it restores.
    pub(super) const fn restores(&self) -> Restores {
        match self {
            Self::Redeclared(version) | Self::MovedBack(version) => Restores::Version(*version),
            Self::Declared | Self::Moved | Self::MovedOwn => Restores::Nothing,
        }
    }
}
