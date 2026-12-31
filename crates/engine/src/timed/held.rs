//! The trigger kinds a wall holds.

use crate::timed::administration::Administration;
use crate::timed::automation::Automation;
use crate::timed::fired::Fired;
use crate::timed::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::shelf::Shelf;
use unit::triggers::{Origin, Trigger};

/// The trigger kinds of one wall, each at the version in force, and what each has started. Held by the wall's writer, changed only
/// by what its own writes make (`declared`, `fired`), each change a new `Timed`, so a batch that is rolled back is put back by
/// keeping the one before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timed {
    pub(super) triggers: Shelf<Trigger>,
    /// The time of the act that declared the version in force of each kind: before it the version fires nothing.
    pub(super) since: BTreeMap<String, i64>,
    pub(super) tracks: BTreeMap<String, i64>,
    /// The last due time a scheduled kind fired for each unit, by the kind's name: a due time fired is not due again for its unit.
    pub(super) last_on: BTreeMap<(String, Uuid), i64>,
    /// The scheduled kinds in force due at the time their units state under an attribute, by that attribute: written by `declared`
    /// alone, beside the shelf, so a declaration of the attribute is held to them by one keyed read (`admits`).
    pub(super) due_by: BTreeMap<Uuid, BTreeSet<String>>,
    /// The wall's automation agent, from its founding act, or that the founding started none.
    pub(super) automation: Automation,
    /// The wall's platform administration agent, from the act that started it, or that none is started.
    pub(super) administration: Administration,
}

impl Timed {
    /// The trigger kinds of `wall`: none yet.
    #[must_use]
    pub const fn empty(wall: Uuid) -> Self {
        Self {
            triggers: Shelf::of(wall),
            since: BTreeMap::new(),
            tracks: BTreeMap::new(),
            last_on: BTreeMap::new(),
            due_by: BTreeMap::new(),
            automation: Automation::Unstarted,
            administration: Administration::Unstarted,
        }
    }

    /// The wall's platform administration agent, or that none is started.
    #[must_use]
    pub fn administration(&self) -> Administration {
        self.administration.clone()
    }

    /// The wall's automation agent, or that its founding act started none.
    #[must_use]
    pub fn automation(&self) -> Automation {
        self.automation.clone()
    }

    /// When the kind `kind` last fired on `unit`: one keyed read of `last_on`.
    pub(super) fn fired_on(&self, kind: &str, unit: Uuid) -> Fired {
        match self.last_on.get(&(kind.to_owned(), unit)) {
            Some(was) => Fired::At(*was),
            None => Fired::Never,
        }
    }

    /// How many times the kind `name` has started: every kind in force is tracked from its declaration on (`declared`), so a kind
    /// that is not tracked is no kind in force.
    ///
    /// # Errors
    /// `CauseKindNotInForce` for a kind the wall never declared.
    pub(super) fn started(&self, name: &str) -> Result<i64, Refusal> {
        self.tracks.get(name).copied().ok_or(Refusal::CauseKindNotInForce)
    }

    /// Whether the wall holds a scheduled kind: a writer that holds none has nothing to look at the clock for.
    #[must_use]
    pub fn schedules(&self) -> bool {
        self.triggers.each().any(|kind| matches!(kind.body().origin(), Origin::Scheduled { .. }))
    }
}
