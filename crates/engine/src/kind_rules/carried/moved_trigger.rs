//! Says which trigger kind version a carrying act moves its wall to.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::restored::Restored;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::kinds::Held;
use unit::shelf::Version;
use unit::triggers::Trigger;

/// The trigger kind version a wall takes by the act `act` that carries `held`: a wall's move to a trigger kind's version, which the
/// wall's trigger kinds take (`crate::timed::Timed::moved_under`); none for a project's declaration of one, which is a definition
/// only and fires nothing (founder, 2026-12-15: "Trigger: A"), and none for a version of any other class. The one place the case is
/// read, for the act a writer judges (`Carried::moved_trigger`) and the act a replay reads (`Restored::moved_trigger`).
const fn moved_trigger<'a>(act: &Act, held: &'a Held) -> Option<&'a Version<Trigger>> {
    match (act, held) {
        (Act::Moved, Held::Trigger(version)) => Some(version),
        (Act::Declared, Held::Trigger(_)) | (Act::Declared | Act::Moved, Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_)) => None,
    }
}

impl Restored {
    /// The trigger kind version the sealed act moved its wall to, as `moved_trigger` reads it: none for any other act.
    #[must_use]
    pub const fn moved_trigger(&self) -> Option<&Version<Trigger>> {
        moved_trigger(&self.act, self.row.held())
    }
}

impl Carried {
    /// The trigger kind version the act moves its wall to, as `moved_trigger` reads it: none for any other act.
    #[must_use]
    pub const fn moved_trigger(&self) -> Option<&Version<Trigger>> {
        moved_trigger(&self.act(), &self.held)
    }
}
