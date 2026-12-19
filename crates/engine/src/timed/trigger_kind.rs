//! The kind in force a command's trigger is realized under.

use crate::command::whole::Command;
use crate::kind_rules::kinds::Held;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::timed::held::Timed;
use crate::timed::named::Named;
use crate::timed::refusal::Refusal;
use unit::triggers::Origin;

impl Timed {
    /// The trigger kind in force that `command`'s trigger is realized under, when the command names one (a signed command by its typed
    /// field, a caused one by its cause): at a version no lower than the first and no higher than the one in force, as the judge
    /// resolves a pin, and with the origin the trigger has, signed for a signed command, caused for a firing. `None` for a command that
    /// names none, which is under the generic Trigger kind, shipped in the crates and describing no attribute.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind or a version not in force; `SignedTriggerNamesCausedKind` or `CausedTriggerNamesSignedKind`
    /// for a kind of the other origin.
    pub fn trigger_kind(&self, command: &Command) -> Result<crate::command::Realized<Held>, KindRule> {
        let named = match command.started() {
            crate::command::Started::ByKind(initiated) => Named::Caused(initiated.caused().kind(), initiated.caused().version()),
            crate::command::Started::ByOrigin => match command.trigger_kind_named() {
                crate::command::Realized::Kind(under) => Named::Signed(under.name(), under.version()),
                crate::command::Realized::Generic => Named::Generic,
            },
        };
        // The kind named, in force at a version no higher than the one in force.
        let pinned = |name: &str, version: i64| -> Result<Held, KindRule> {
            let kind = self.triggers.in_force(name).ok_or(KindRule::UnitOfNoKindInForce)?;
            crate::kind_rules::act_plan::within(&record::start::Under::of(name, version)?, kind.version())?;
            Ok(Held::Trigger(kind.clone()))
        };
        match named {
            Named::Generic => Ok(crate::command::Realized::Generic),
            Named::Signed(name, version) => match self.triggers.in_force(name).map(|kind| kind.body().origin()) {
                Some(Origin::Scheduled { .. } | Origin::Reacting { .. }) => pinned(name, version).and(Err(KindRule::Firing(Refusal::SignedTriggerNamesCausedKind))),
                Some(Origin::Signed) | None => pinned(name, version).map(crate::command::Realized::Kind),
            },
            Named::Caused(name, version) => match self.triggers.in_force(name).map(|kind| kind.body().origin()) {
                Some(Origin::Signed) => pinned(name, version).and(Err(KindRule::Firing(Refusal::CausedTriggerNamesSignedKind))),
                Some(Origin::Scheduled { .. } | Origin::Reacting { .. }) | None => pinned(name, version).map(crate::command::Realized::Kind),
            },
        }
    }
}
