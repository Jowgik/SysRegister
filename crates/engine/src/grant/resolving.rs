//! What is named of a call, resolved under the kind the wall holds.

use crate::grant::calling::Calling;
use crate::grant::naming::Naming;
use crate::kind_rules::kinds::{Held as KindHeld, WallKinds};
use crate::kind_rules::refusal::Rule as KindRule;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::operations::Operation as Kind;

impl Naming {
    /// The Operation kind the wall holds that this call names: of this name, at exactly the version the call names, and that version the
    /// one in force on the wall. No other version is expanded in its place.
    ///
    /// # Errors
    /// `OperationNotHeld` when the wall holds no Operation kind of this name, `OperationVersionNotInForce` when the version called
    /// is not the one in force.
    pub(super) fn held<'k>(&self, kinds: &'k WallKinds) -> Result<&'k Kind, KindRule> {
        match kinds.in_force(self.kind.name()) {
            Some(KindHeld::Operation(held)) if self.kind.version() == held.version() => Ok(held.body()),
            Some(KindHeld::Operation(_other_version)) => Err(KindRule::OperationVersionNotInForce),
            Some(KindHeld::Entity(_) | KindHeld::Agent(_) | KindHeld::Membership(_) | KindHeld::Transaction(_) | KindHeld::Trigger(_)) | None => Err(KindRule::OperationNotHeld),
        }
    }

    /// The call as the kind the wall holds expands it: the held kind of this name, an Operation kind, at exactly the version the
    /// call names and that version the one in force on the wall, its parameters met by the arguments.
    ///
    /// # Errors
    /// `OperationNotHeld` when the wall holds no Operation kind of this name, `OperationVersionNotInForce` when the version called
    /// is not the one in force, the kind's own refusal, whole, when the arguments do not meet the held kind's parameters (`KindRule::Unit`).
    pub(crate) fn resolve(&self, kinds: &WallKinds) -> Result<Calling, KindRule> {
        let held = self.held(kinds)?;
        let _parts = held.call_with(&self.borrowed(), &self.borrowed_units()).map_err(KindRule::Unit)?;
        Ok(Calling::of(held))
    }

    /// The arguments as the held kind reads them.
    pub(super) fn borrowed(&self) -> Vec<(&str, FactValue)> {
        self.arguments.iter().map(|(name, value)| (name.as_str(), value.clone())).collect()
    }

    /// The existing units the call hands in, each with the name of the unit kind its parameter declares, read from the held kind:
    /// the one source of the kind name (`unit::operations::ParameterType::Unit`), what the expansion and the plan read.
    ///
    /// # Errors
    /// As `held`; `OperationArgumentsWrong` for a unit parameter the call hands no unit for.
    pub(crate) fn handed_kinds<'k>(&self, kinds: &'k WallKinds) -> Result<Vec<(Uuid, &'k str)>, KindRule> {
        let held = self.held(kinds)?;
        // The unit arguments keyed by their parameter: `call_with` refuses a parameter given twice, so each key is given once.
        let handed: BTreeMap<&str, Uuid> = self.borrowed_units().into_iter().collect();
        held.unit_parameters().map(|(parameter, kind)| handed.get(parameter).map(|unit| (*unit, kind)).ok_or(KindRule::OperationArgumentsWrong)).collect()
    }

    /// The unit arguments as the held kind reads them.
    pub(super) fn borrowed_units(&self) -> Vec<(&str, Uuid)> {
        self.units.iter().map(|(name, unit)| (name.as_str(), *unit)).collect()
    }
}
