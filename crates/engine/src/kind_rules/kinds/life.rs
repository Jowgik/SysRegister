//! Says where a kind stands between its force on a wall and its end.

use crate::cause::Cause;
use crate::kind_rules::ending::{EndRefusal, EndStep, KindEnd};
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use base::limits::KIND_DEPRECATION_MONTHS;
use base::time::months_after;

/// Where a kind of a wall stands at one time (design.md 4.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Life {
    /// The wall's records give the kind no end.
    InForce,
    /// The kind is deprecated: its units start and change as before until it ends.
    Deprecated {
        /// When it ends, in microseconds.
        ends: i64,
    },
    /// The kind's end has come: its units and their history are read, and none is started or changed.
    Retired {
        /// When it ended, in microseconds.
        at: i64,
    },
}

impl WallKinds {
    /// Where the kind named `name` stands at the time `at`: a kind is retired from its end on, that time included.
    #[must_use]
    pub fn life(&self, name: &str, at: i64) -> Life {
        match self.ends_of(name) {
            None => Life::InForce,
            Some(ends) if at < ends => Life::Deprecated { ends },
            Some(ended) => Life::Retired { at: ended },
        }
    }

    /// When the kind named `name` ends, none for one no act gave an end or that the wall holds no version of.
    pub(super) fn ends_of(&self, name: &str) -> Option<i64> {
        self.in_force.get(name).and_then(|kept| kept.ends)
    }

    /// Whether the wall's records give any kind an end: a wall with none asks nothing more of an act.
    pub(crate) fn any_ends(&self) -> bool {
        self.in_force.values().any(|kept| kept.ends.is_some())
    }

    /// The names of the kinds whose units the wall may start and change by their versions: those it moved to, and an Agent kind it declared
    /// as its own project, in order.
    pub fn usable_names(&self) -> impl Iterator<Item = &str> {
        self.in_force.iter().filter(|(_name, kept)| kept.usable()).map(|(name, _kept)| name.as_str())
    }

    /// These kinds once an act at its time `time` takes the step `end` of a kind's end. `self` is left as it was, so a step is judged
    /// before it is held.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind the wall moved to no version of; `KindRetired` for any step of a kind whose end has come;
    /// `KindDeprecated` for a second deprecation; `KindNotDeprecated` for an end moved or taken back of a kind that has none;
    /// `KindEndPassed` for an end that is not after `time`; the abstract unit's refusal of an end past what a time holds.
    pub(crate) fn ending(&self, end: &KindEnd, time: i64) -> Result<Self, Cause> {
        let _held = self.usable(end.kind()).map_err(Cause::Kind)?;
        match (self.life(end.kind(), time), end.step()) {
            (Life::Retired { .. }, EndStep::Deprecated | EndStep::EndsAt(_) | EndStep::Kept) => return Err(Cause::Ended(EndRefusal::KindRetired)),
            (Life::Deprecated { .. }, EndStep::Deprecated) => return Err(Cause::Ended(EndRefusal::KindDeprecated)),
            (Life::InForce, EndStep::EndsAt(_) | EndStep::Kept) => return Err(Cause::Ended(EndRefusal::KindNotDeprecated)),
            (Life::Deprecated { .. }, EndStep::EndsAt(at)) if *at <= time => return Err(Cause::Ended(EndRefusal::KindEndPassed)),
            (Life::Deprecated { .. }, EndStep::EndsAt(_) | EndStep::Kept) | (Life::InForce, EndStep::Deprecated) => {}
        }
        self.ended(end, time).map_err(Cause::Unit)
    }

    /// These kinds as the step `end` of an act at `time` leaves them, judged where the act was (`ending`): what a load reads back of the
    /// record's applied acts, in the wall's sequence. A kind the wall holds no version of, as when the audit holds its move out, has
    /// nothing to end.
    ///
    /// # Errors
    /// The abstract unit's refusal of an end past what a time holds.
    pub(crate) fn ended(&self, end: &KindEnd, time: i64) -> Result<Self, base::refusal::Refusal> {
        let ends = match end.step() {
            EndStep::Deprecated => Some(months_after(time, KIND_DEPRECATION_MONTHS)?),
            EndStep::EndsAt(at) => Some(*at),
            EndStep::Kept => None,
        };
        let mut after = self.clone();
        if let Some(kept) = after.in_force.get_mut(end.kind()) {
            kept.ends = ends;
        }
        Ok(after)
    }
}
