//! What is named of a call, resolved under the kind the wall holds.

use crate::grant::calling::Calling;
use crate::grant::naming::Naming;
use crate::kind_rules::kinds::{Held as KindHeld, WallKinds};
use crate::kind_rules::refusal::Rule as KindRule;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::operations::{Chain, Flat, Operation as Kind, ParameterType};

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

    /// The kind called with every operation kind its calls reach, each at the version the wall holds in force (ADR 0018: "Expansion
    /// flattens recursively from the declaration versions the wall holds").
    ///
    /// # Errors
    /// As `held`; the refusal of `Chain::of`, whole, which the act that carried the version was judged by (`WallKinds::carry`).
    pub(super) fn chain<'k>(&self, kinds: &'k WallKinds) -> Result<Chain<'k>, KindRule> {
        kinds.chain_of(self.held(kinds)?).map_err(KindRule::Unit)
    }

    /// The call flattened: the one expansion of its arguments, which the change set, the operations called, the grants needed and the
    /// kinds judged are all read from.
    ///
    /// # Errors
    /// As `chain`; the kind's own refusal, whole, when the arguments do not meet the held kind's parameters or the expansion is over the
    /// ceiling of an act (`KindRule::Unit`).
    pub(crate) fn flat(&self, kinds: &WallKinds) -> Result<Flat, KindRule> {
        self.chain(kinds)?.call(&self.arguments).map_err(KindRule::Unit)
    }

    /// The call as the kind the wall holds expands it: the held kind of this name, an Operation kind, at exactly the version the
    /// call names and that version the one in force on the wall, its parameters met by the arguments.
    ///
    /// # Errors
    /// As `flat`.
    pub(crate) fn resolve(&self, kinds: &WallKinds) -> Result<Calling, KindRule> {
        Ok(Calling::of(self.held(kinds)?, &self.flat(kinds)?))
    }

    /// The existing units the call hands in, each with the name of the unit kind its parameter or its item's field declares, read from
    /// the held kind: the one source of the kind name (`unit::operations::ParameterType::Unit`), what the expansion and the plan read. A
    /// nested call hands on only these, each to a parameter of the same kind (`Chain::of`), so they are every unit the call is given.
    ///
    /// # Errors
    /// As `held`; `OperationArgumentsWrong` for a unit parameter every call gives, a list or a unit field the call gives nothing for.
    pub(crate) fn handed_kinds<'k>(&self, kinds: &'k WallKinds) -> Result<Vec<(Uuid, &'k str)>, KindRule> {
        let held = self.held(kinds)?;
        // The unit arguments keyed by their parameter: `Chain::call` refuses a parameter given twice, so each key is given once.
        let handed: BTreeMap<&str, Uuid> = self.handed().iter().map(|(name, unit)| (name.as_str(), *unit)).collect();
        let mut units: Vec<(Uuid, &'k str)> = held.unit_parameters().map(|(parameter, kind)| handed.get(parameter).map(|unit| (*unit, kind)).ok_or(KindRule::OperationArgumentsWrong)).collect::<Result<_, _>>()?;
        for (parameter, typed) in held.optional_parameters() {
            match (typed, handed.get(parameter)) {
                (ParameterType::Unit(kind), Some(unit)) => units.push((*unit, kind)),
                (ParameterType::Unit(_), None) | (ParameterType::Fact(_), Some(_) | None) => {}
            }
        }
        let lists: BTreeMap<&str, &[unit::operations::Item]> = self.lists().iter().map(|(name, items)| (name.as_str(), items.as_slice())).collect();
        for (parameter, fields) in held.list_parameters() {
            for item in *lists.get(parameter).ok_or(KindRule::OperationArgumentsWrong)? {
                let given: BTreeMap<&str, Uuid> = item.units().iter().map(|(name, unit)| (name.as_str(), *unit)).collect();
                for (field, typed) in fields {
                    match typed {
                        ParameterType::Unit(kind) => units.push((*given.get(field.as_str()).ok_or(KindRule::OperationArgumentsWrong)?, kind)),
                        ParameterType::Fact(_) => {}
                    }
                }
            }
        }
        Ok(units)
    }
}
