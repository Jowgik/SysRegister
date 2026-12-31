//! One update of a wall's kinds, as its act records it.

use crate::command::ActFacts;
use crate::kind_rules::carried::{Carried, Restores};
use crate::kind_rules::ending::{EndStep, KindEnd};
use crate::kind_rules::kinds::{HeldKind, Life};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::updates::reason::UpdateReason;
use crate::kind_rules::updates::tag::{Stepped, UpdateTag};
use crate::refusal::Refusal;
use base::id::Uuid;

/// What an update changes of its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changes {
    /// The version declared or moved to, and the earlier version whose body it restores.
    Version(i64, Restores),
    /// The end the step gives the kind: the time stated by a moved end; none for a deprecation, whose end is counted from the act's time, and
    /// for a kind put back.
    End(Option<i64>),
}

/// One update of a wall's kinds: its tag, the kind, what it changes and the reason its act is signed with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    tag: UpdateTag,
    kind: String,
    changes: Changes,
    reason: UpdateReason,
}

/// The updates a stored act makes, as its command states them.
#[derive(Debug, Clone)]
pub enum Updated {
    /// These, in order: the version the act carries, then the step of a kind's end it takes. None for an act that updates no kind.
    Read(Vec<Update>),
    /// What the act states of an update does not read back: the refusal of it, which the act was refused with.
    Unread(Refusal),
}

impl Update {
    /// The updates an act of `wall` under the id `act` makes: `facts` are those its action states, `stepped` whether it changes units and
    /// `reason` the text it is signed with.
    ///
    /// # Errors
    /// The refusal of a carried version or of a step that does not read (`Carried::stored`, `KindEnd::read`).
    pub(super) fn each(wall: Uuid, act: Uuid, facts: &ActFacts, stepped: &Stepped, reason: &str) -> Result<Vec<Self>, Rule> {
        let reason = UpdateReason::recorded(reason);
        let mut updates = Vec::new();
        if Carried::marked(facts) {
            let carried = Carried::stored(wall, act, facts.stated().filter(|fact| Carried::owns(fact.attribute())).map(|fact| (fact.attribute(), fact.value())))?;
            let (tag, held) = (UpdateTag::of_version(&carried.act(), carried.restores(), stepped), carried.row().held());
            updates.push(Self { tag, kind: held.name().to_owned(), changes: Changes::Version(held.version(), carried.restores().clone()), reason: reason.clone() });
        }
        if let Some(end) = KindEnd::read(facts)? {
            let ends = match end.step() {
                EndStep::EndsAt(at) => Some(*at),
                EndStep::Deprecated | EndStep::Kept => None,
            };
            updates.push(Self { tag: UpdateTag::of_step(end.step()), kind: end.kind().to_owned(), changes: Changes::End(ends), reason });
        }
        Ok(updates)
    }

    /// The retirement of the kind this update, the last step of its end, ends, once the kind stands retired at `life`: no act makes it, so its
    /// reason is this step's. None while the kind is in force or deprecated.
    #[must_use]
    pub fn retired(&self, life: &Life) -> Option<Self> {
        match life {
            Life::Retired { at } => Some(Self { tag: UpdateTag::Retired, kind: self.kind.clone(), changes: Changes::End(Some(*at)), reason: self.reason.clone() }),
            Life::InForce | Life::Deprecated { .. } => None,
        }
    }

    /// The tag.
    #[must_use]
    pub const fn tag(&self) -> &UpdateTag {
        &self.tag
    }

    /// The name of the kind updated.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// What it changes.
    #[must_use]
    pub const fn changes(&self) -> &Changes {
        &self.changes
    }

    /// Why it is made.
    #[must_use]
    pub const fn reason(&self) -> &UpdateReason {
        &self.reason
    }
}
