//! What each firing of a caused trigger calls.

use crate::Pinned;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What each firing of a caused trigger calls: an Operation kind, by its name and its version (design.md 4.1 and 4.2: an act is one
/// operation, called by an agent with its grant), the attribute of the unit the act states, the parameter whose argument it states
/// there (`stated`), and for each parameter of the operation the attribute of the followed kind whose fact supplies it (founder,
/// 2026-11-19: "yes. build it and run the bars"; design.md 4.1: "The caller supplies every amount", and "kinds are generic
/// description" of 2026-11-16: the kind holds attribute ids and parameter names, never a value). At a firing the writer reads each
/// source fact of the unit as it stands and calls the operation with them: the engine computes nothing. Made only by `new`, which
/// takes the sources, so a call with no source for its parameters is not made here; the writer holds the sources to the operation
/// kind's own parameters when the kind is declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub(super) operation: Pinned,
    pub(super) target: Uuid,
    pub(super) stated: String,
    pub(super) sources: BTreeMap<String, Uuid>,
}

impl Call {
    /// A call of the Operation kind `operation` at `version` that states, as the fact of `target` on the unit, the argument of the
    /// parameter `stated`; each pair of `sources` names a parameter and the attribute whose fact on the unit supplies it.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name; `VersionBelowOne` of the record unit for a version below 1; `Unsatisfiable` for no
    /// source at all (the act would state nothing); `ParameterRepeated` for a parameter sourced twice; `ParameterUnknown` when
    /// `stated` is not among the sourced parameters.
    pub fn new(operation: &str, version: i64, target: Uuid, stated: &str, sources: &[(&str, Uuid)]) -> Result<Self, Refusal> {
        let mut held = BTreeMap::new();
        for (parameter, attribute) in sources {
            if held.insert(base::text::named(parameter)?, *attribute).is_some() {
                return Err(Refusal::ParameterRepeated);
            }
        }
        if held.is_empty() {
            return Err(Refusal::Unsatisfiable);
        }
        let stated = base::text::named(stated)?;
        if !held.contains_key(&stated) {
            return Err(Refusal::ParameterUnknown);
        }
        Ok(Self { operation: Pinned::of(operation, version)?, target, stated, sources: held })
    }

    /// The name of the Operation kind.
    #[must_use]
    pub fn operation(&self) -> &str {
        self.operation.name()
    }

    /// The version of the Operation kind.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.operation.version()
    }

    /// The attribute of the fact the act states on the unit.
    #[must_use]
    pub const fn target(&self) -> Uuid {
        self.target
    }

    /// The parameter whose argument the act states as the fact of the target.
    #[must_use]
    pub fn stated(&self) -> &str {
        &self.stated
    }

    /// Each parameter and the attribute whose fact supplies it, in the order of the parameters' names.
    pub fn sources(&self) -> impl Iterator<Item = (&str, Uuid)> + '_ {
        self.sources.iter().map(|(parameter, attribute)| (parameter.as_str(), *attribute))
    }

    /// The attribute whose fact supplies `parameter`, when the call sources it.
    #[must_use]
    pub fn source(&self, parameter: &str) -> Option<Uuid> {
        self.sources.get(parameter).copied()
    }
}
