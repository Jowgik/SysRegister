//! Traces a moved version to the project's act that declared it.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::source::Source;
use crate::kind_rules::carried::stated::keyed;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::refusal::Rule;
use ed25519_dalek::VerifyingKey;
use super::version_of;

impl Carried {
    /// Whether the project's wall sealed an act that declared exactly this version: the carried declaring act verifies against the
    /// sealer's key alone (`Declaring::proves`), is of the wall the move names, is a declaring act, and states this name, version, class
    /// and body. No other wall is read (design.md 4.7: "each wall verifies alone").
    ///
    /// # Errors
    /// `DeclaringActAbsent` for a project's declaring act or a wall's own move, which carry none; `DeclaringActNotTheVersion` for an
    /// act that is not the project's declaration of this version; the refusals of `Declaring::proves`; for an act whose facts do not
    /// read as a version, the refusal of that read (`version_of`), whole.
    pub fn traced(&self, sealer: &VerifyingKey) -> Result<(), Rule> {
        let (Source::Moved, Some(declaring)) = (&self.source, &self.declaring) else {
            return Err(Rule::DeclaringActAbsent);
        };
        let action = declaring.proves(sealer)?;
        let (stated, repeated) = keyed(action.facts().iter().map(|fact| (fact.attribute(), fact.value())));
        if repeated {
            return Err(Rule::BodyMalformed);
        }
        let (act, project, held) = version_of(&stated)?;
        let same = act == Act::Declared && action.wall() == self.project && project == self.project && held == self.held;
        if same { Ok(()) } else { Err(Rule::DeclaringActNotTheVersion) }
    }
}
