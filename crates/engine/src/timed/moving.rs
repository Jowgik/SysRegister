//! A trigger kind version put in force by a wall's move.

use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::timed::held::Timed;
use crate::timed::statement::KindStatement;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;
use unit::shelf::{Shelf, Version};
use unit::triggers::{Due, Origin, Trigger};

impl Timed {
    /// These kinds with the trigger kind version `version` in force as the wall moves to it now (design.md 4.7: "Each wall takes a
    /// version by its own sealed move act"): its name held to the trigger kind's own limits (`KindStatement::name_fits`), then judged as
    /// a declaration is (`judged`) against the kinds `kinds` holds once the move applies, then in force (`moved`). A project's
    /// declaring act puts no trigger kind here: on the project it is a definition only and fires nothing; its automation agent and its
    /// call are judged on each wall that moves to it. A replay puts what the record holds in force again with `moved`.
    ///
    /// # Errors
    /// `KindNameBlank`, `KindNameTooLong`, `NoAutomationAgent` and the refusals of `call_holds`.
    pub fn moved_under(&self, version: &Version<Trigger>, at: i64, kinds: &WallKinds) -> Result<Self, KindRule> {
        KindStatement::name_fits(version.name()).map_err(KindRule::Firing)?;
        self.judged(version.body(), kinds)?;
        self.moved(version, at)
    }

    /// These kinds with `version` in force at its own number, as the wall's move act at `at` took it (`moved_under`), or as a replay
    /// reads that act again.
    ///
    /// # Errors
    /// `NoAutomationAgent` for a caused kind on a wall with no automation agent.
    pub fn moved(&self, version: &Version<Trigger>, at: i64) -> Result<Self, KindRule> {
        self.agent_for(version.body()).map_err(KindRule::Firing)?;
        let triggers = self.triggers.moved(version.clone());
        Ok(self.holding(triggers, version.name(), version.body(), at))
    }

    /// These kinds once `triggers`, the shelf with the kind `name` of body `body` in force, replaces theirs at the time `at`: the one
    /// place the kind's due attribute, its time in force and its count are kept.
    fn holding(&self, triggers: Shelf<Trigger>, name: &str, body: &Trigger, at: i64) -> Self {
        let mut next = self.clone();
        // The version replaced is due by its attribute no more; the version taken is, when it is due at a time its units state.
        if let Some(was) = self.triggers.in_force(name)
            && let Origin::Scheduled { due: Due::Fact { attribute }, .. } = was.body().origin()
            && let Some(kinds) = next.due_by.get_mut(attribute)
        {
            let _was_due = kinds.remove(name);
            if kinds.is_empty() {
                let _none_due = next.due_by.remove(attribute);
            }
        }
        if let Origin::Scheduled { due: Due::Fact { attribute }, .. } = body.origin() {
            let kinds = match next.due_by.entry(*attribute) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(BTreeSet::new()),
            };
            let _now_due = kinds.insert(name.to_owned());
        }
        next.triggers = triggers;
        let _before = next.since.insert(name.to_owned(), at);
        // Tracked from its first declaration on: a later version goes on counting the kind's starts.
        let _held = next.tracks.entry(name.to_owned()).or_insert(0);
        next
    }
}
