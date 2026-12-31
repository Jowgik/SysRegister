//! Traces a carried version to the project's act that declared it.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::source::{Restores, Source};
use crate::kind_rules::carried::stated::keyed;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::declaring::Declaring;
use crate::kind_rules::kinds::{Held, HeldKind};
use crate::kind_rules::refusal::Rule;
use ed25519_dalek::VerifyingKey;
use super::{restores_of, version_of};

impl Carried {
    /// Whether the project's wall sealed an act that declared exactly this version: the carried declaring act verifies against the
    /// sealer's key alone (`Declaring::proves`), is of the wall the move names, is a declaring act, and states this name, version, class
    /// and body; a move of a rollback names the version that act restores. No other wall is read (design.md 4.7: "each wall verifies
    /// alone").
    ///
    /// # Errors
    /// `DeclaringActAbsent` for a project's declaring act or a wall's own move, which carry none; `DeclaringActNotTheVersion` for an
    /// act that is not the project's declaration of this version, or restores another version than the move says; the refusals of
    /// `Declaring::proves`; for an act whose facts do not read as a version, the refusal of that read (`version_of`), whole.
    pub fn traced(&self, sealer: &VerifyingKey) -> Result<(), Rule> {
        let (Source::Moved | Source::MovedBack(_), Some(declaring)) = (&self.source, &self.declaring) else {
            return Err(Rule::DeclaringActAbsent);
        };
        let (held, restores) = self.declared_by(declaring, sealer)?;
        // A wall may take a version that restores another by an ordinary move, as one that never held the version rolled back does.
        let agrees = match self.source.restores() {
            Restores::Nothing => true,
            named @ Restores::Version(_) => named == restores,
        };
        if held == self.held && agrees { Ok(()) } else { Err(Rule::DeclaringActNotTheVersion) }
    }

    /// Whether a project's declaration of a rollback restores the version it names: the act it carries verifies against the sealer's key
    /// alone, is the project's declaration of the version of that number, earlier than this one, and states this name, class and body. That
    /// version is one that restores none itself, so a rollback names where its body was first declared and carries one act, however many
    /// rollbacks came before. A declaration that is no rollback carries no act and has nothing to prove.
    ///
    /// # Errors
    /// `DeclaringActAbsent` for a move, or a rollback that carries no act; `DeclaringActNotTheVersion` for an act that is not the project's
    /// first declaration of the version named; the refusals of `traced`'s reads.
    pub fn redeclares(&self, sealer: &VerifyingKey) -> Result<(), Rule> {
        match (&self.source, &self.declaring) {
            (Source::Declared, None) => Ok(()),
            (Source::Redeclared(version), Some(declaring)) => {
                let (earlier, restores) = self.declared_by(declaring, sealer)?;
                let same = earlier.version() == *version && earlier.name() == self.held.name() && earlier.class() == self.held.class() && earlier.encoded() == self.held.encoded();
                if same && *version < self.held.version() && restores == Restores::Nothing { Ok(()) } else { Err(Rule::DeclaringActNotTheVersion) }
            }
            (Source::Declared, Some(_)) | (Source::Redeclared(_), None) | (Source::Moved | Source::MovedBack(_) | Source::MovedOwn, _) => Err(Rule::DeclaringActAbsent),
        }
    }

    /// The version `declaring`, an act of this version's project, declared, and the version that one restores.
    ///
    /// # Errors
    /// `DeclaringActNotTheVersion` for an act of another wall or project, or one that declares none; the refusals of `Declaring::proves` and
    /// of `version_of`.
    fn declared_by(&self, declaring: &Declaring, sealer: &VerifyingKey) -> Result<(Held, Restores), Rule> {
        let action = declaring.proves(sealer)?;
        let (stated, repeated) = keyed(action.facts().iter().map(|fact| (fact.attribute(), fact.value())));
        if repeated {
            return Err(Rule::BodyMalformed);
        }
        let (act, project, held) = version_of(&stated)?;
        if act == Act::Declared && action.wall() == self.project && project == self.project { Ok((held, restores_of(&stated)?)) } else { Err(Rule::DeclaringActNotTheVersion) }
    }
}
