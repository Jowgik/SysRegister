//! Keeps each agent's refusals since its last applied act, and the typed history of their attempts.
//!
//! Decided 2026-11-14b, A and B: two refusals are the same when they share the agent, the operation called and the cause with no
//! applied act of that agent between them; the first is recorded in full as its refusal transaction (the refusal act) and each
//! repeat is a recorded attempt in the wall's `repeats` table, never a refusal act or a second attempt table. This type is the
//! one owner of the history in the writer's memory: its per-attempt count, first and last time, actor and the first refusal's
//! transaction.

use super::whole::Memory;
use crate::app_refusal::AppRefusal;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::refusal_history::RefusalHistory;
use action::operation::Called;
use base::id::Uuid;
use std::collections::BTreeMap;
use transaction::Header;

/// One agent's refusals since its last applied act, each with the history of its attempts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusals {
    by_actor: BTreeMap<Uuid, BTreeMap<(Called<Cause>, Cause), RefusalHistory>>,
    app: BTreeMap<(Uuid, String), AppRefusal>,
}

impl Refusals {
    /// No refusal held yet.
    #[must_use]
    pub const fn none() -> Self {
        Self { by_actor: BTreeMap::new(), app: BTreeMap::new() }
    }

    /// The first refusal of `actor` calling `called` by `cause`, recorded by transaction `first` at `time`: kept as the first
    /// of its history when none stands, and the existing history otherwise.
    pub(crate) fn first(&mut self, actor: Uuid, called: Called<Cause>, cause: Cause, first: Uuid, time: i64) -> RefusalHistory {
        let held = match self.by_actor.entry(actor) {
            std::collections::btree_map::Entry::Occupied(held) => held.into_mut(),
            std::collections::btree_map::Entry::Vacant(new) => new.insert(BTreeMap::new()),
        };
        let history = held.entry((called, cause)).or_insert_with(|| RefusalHistory::from_first(actor, first, time));
        history.clone()
    }

    /// The next attempt of the history of `actor` calling `called` by `cause`, at `time`: its count rises and its last time
    /// moves; none when no such refusal stands.
    ///
    /// # Errors
    /// `AttemptsBeyondCount` when the count would pass the largest a count holds.
    pub(crate) fn repeated(&mut self, actor: Uuid, called: &Called<Cause>, cause: &Cause, time: i64) -> Result<Option<RefusalHistory>, Refusal> {
        let Some(entry) = self.by_actor.get_mut(&actor).and_then(|held| held.get_mut(&(called.clone(), cause.clone()))) else {
            return Ok(None);
        };
        let next = entry.next(time)?;
        *entry = next.clone();
        Ok(Some(next))
    }

    /// The history of `actor`'s refusals calling `called` by `cause`, when one stands.
    #[must_use]
    pub fn history(&self, actor: Uuid, called: Called<Cause>, cause: Cause) -> Option<&RefusalHistory> {
        self.by_actor.get(&actor)?.get(&(called, cause))
    }

    /// An applied act of `actor` clears its refusals.
    pub(crate) fn clear(&mut self, actor: Uuid) {
        let _cleared = self.by_actor.remove(&actor);
    }

    /// Declares an app-declared refusal by `actor` with `reason` at `at`, in the one refusal owner, apart from rule refusals.
    ///
    /// # Errors
    /// `ReasonBlank`, `TextHoldsNul` or `TextTooLong` from the one check of a transaction's reason (`transaction::stated_reason`);
    /// `AttemptsBeyondCount` when the count would pass the largest a count holds.
    pub(crate) fn app_declared(&mut self, actor: Uuid, reason: &str, at: i64) -> Result<AppRefusal, Refusal> {
        let reason = transaction::stated_reason(reason).map_err(Refusal::Transaction)?;
        let key = (actor, reason.clone());
        let next = match self.app.get(&key) {
            Some(was) => {
                let count = was.count().checked_add(1).ok_or(Refusal::AttemptsBeyondCount)?;
                AppRefusal::declared(actor, reason, count, was.first_time(), was.last_time().max(at))
            }
            None => AppRefusal::declared(actor, reason, 1, at, at),
        };
        let _was = self.app.insert(key, next.clone());
        Ok(next)
    }

    /// The app-declared refusal of `actor` with `reason`, when one stands.
    #[must_use]
    pub fn app_refusal(&self, actor: Uuid, reason: &str) -> Option<&AppRefusal> {
        self.app.get(&(actor, String::from(reason)))
    }
}

impl Memory {
    /// The agent's act kept: an applied act clears its refusals, a refused one, recorded in full by the transaction of `header`,
    /// joins them with the first attempt of its history.
    pub fn acted<M>(&mut self, agent: Uuid, called: Called<Cause>, header: &Header<Cause, M>) {
        match header.outcome() {
            transaction::outcome::Outcome::<Cause>::Applied => self.refusals.clear(agent),
            transaction::outcome::Outcome::<Cause>::Refused(cause) => {
                let _first = self.refusals.first(agent, called, cause, header.id(), header.time());
            }
        }
    }

    /// The typed engine path of an app-declared refusal: the app states `reason` for `actor` at `at`, recorded in the one
    /// refusal owner with its actor, reason, count, first time and last time, never as a rule refusal.
    ///
    /// # Errors
    /// As `Refusals::app_declared`.
    pub fn app_refused(&mut self, actor: Uuid, reason: &str, at: i64) -> Result<AppRefusal, Refusal> {
        self.refusals.app_declared(actor, reason, at)
    }

    /// The app-declared refusal of `actor` with `reason`, when one stands.
    #[must_use]
    pub fn app_refusal(&self, actor: Uuid, reason: &str) -> Option<&AppRefusal> {
        self.refusals.app_refusal(actor, reason)
    }
}

#[cfg(test)]
mod app_refusal_tests {
    use super::Refusals;
    use crate::refusal::Refusal;
    use base::id;
    use support::failure::{Failure, same};
    use transaction::refusal::Refusal as TransactionRefusal;

    /// Declaring an app refusal counts each declaration, keeps its first time and actor, and keeps another actor's or reason's
    /// declaration apart; a blank reason is refused by the transaction reason's own check.
    #[test]
    fn correct_app_refusals_count_and_time_each_actor_and_reason_apart_from_rule_refusals() -> Result<(), Failure> {
        let (actor, other) = (id::issue(), id::issue());
        let mut refusals = Refusals::none();
        let first = refusals.app_declared(actor, "the app declined the charge", 10)?;
        same("the first declaration", &(first.actor(), first.reason(), first.count(), first.first_time(), first.last_time()), &(actor, "the app declined the charge", 1, 10, 10))?;
        let second = refusals.app_declared(actor, "the app declined the charge", 30)?;
        same("the second declaration", &(second.count(), second.first_time(), second.last_time()), &(2, 10, 30))?;
        same("the stored history by actor and reason", &refusals.app_refusal(actor, "the app declined the charge"), &Some(&second))?;
        let elsewhere = refusals.app_declared(other, "the app declined the charge", 40)?;
        same("another actor's declaration is its own history", &elsewhere.count(), &1)?;
        let another = refusals.app_declared(actor, "the app declined a refund", 50)?;
        same("another reason is its own history", &another.count(), &1)?;
        same("a blank reason is refused", &refusals.app_declared(actor, "  ", 60), &Err(Refusal::Transaction(TransactionRefusal::ReasonBlank)))?;
        same("no history for a reason never declared", &refusals.app_refusal(actor, "never declared").cloned(), &None::<crate::app_refusal::AppRefusal>)
    }
}
