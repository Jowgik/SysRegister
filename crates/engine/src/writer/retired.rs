//! Finds what an act starts or changes of a retired kind.

use crate::cause::Cause;
use crate::command::{Changed, Command, Content, Realized, Started};
use crate::kind_rules::act_plan::{Pinning, Standing as _};
use crate::kind_rules::ending::KindEnd;
use crate::kind_rules::kinds::Life;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use crate::memory::Memory;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Memory {
    /// Each unit and node the act of `command`, its content `content`, starts or changes whose kind is retired at the act's recorded time
    /// `time`, with that kind and when it retired, in the order of their ids: a unit it starts, states facts of or moves value on, and a
    /// node it begins, changes, or takes a member into or out of. The act itself is named by its transaction for a retired kind it is
    /// realized under (the operation kind it calls, those the call reaches, its transaction's and its trigger's kind) and for one whose
    /// end it takes a step of. A member's own facts do not change when it joins or leaves, and an erasure ends no fact, so neither is
    /// named. Empty for an act that touches no retired kind: the one question the writer refuses `KindRetired` by.
    ///
    /// # Errors
    /// The rule that refuses the act's call or its step of a kind's end before any kind of it is known (`Content::called_below`,
    /// `KindEnd::read`).
    pub(super) fn retired_in(&self, command: &Command, content: &Content, time: i64) -> Result<Vec<Suggestion>, Cause> {
        let kinds = self.kinds();
        if !kinds.any_ends() {
            return Ok(Vec::new());
        }
        let mut touched: BTreeSet<(Uuid, String)> = content.starts().iter().map(|starting| (starting.unit(), starting.kind().name().to_owned())).collect();
        // A grant node is the wall's gate, of no kind (`AfterAct::of`).
        touched.extend(content.links().begun().iter().filter(|begun| content.grants(begun.id()).is_none()).map(|begun| (begun.id(), begun.under().name().to_owned())));
        let changed = content.changes().iter().map(|change| match change.changed() {
            Changed::Unit(id) | Changed::Node(id) => id,
        });
        let moved = content.moves().iter().flat_map(|path| [path.from(), path.to()]);
        let stepped = content.links().steps().into_iter().map(|(_member, node, _step)| node);
        for id in changed.chain(moved).chain(stepped) {
            match self.pin_of(id) {
                Pinning::Under(pin) => {
                    let _new = touched.insert((id, pin.name().to_owned()));
                }
                // A unit or node the act itself begins is read above; one the wall does not hold is refused by its own rule.
                Pinning::GrantNode | Pinning::UnknownUnit => {}
            }
        }
        let act = content.transaction();
        touched.extend(self.realized_under(command, content).map_err(Cause::Kind)?.into_iter().map(|kind| (act, kind)));
        let mut named = Vec::new();
        for (id, kind) in touched {
            match kinds.life(&kind, time) {
                Life::Retired { at } => named.push(Suggestion::of(id, Breaks::KindRetired { kind, at })),
                Life::InForce | Life::Deprecated { .. } => {}
            }
        }
        Ok(named)
    }

    /// The names of the kinds the act itself is realized under, and of the kind whose end it takes a step of.
    ///
    /// # Errors
    /// As `retired_in`.
    fn realized_under(&self, command: &Command, content: &Content) -> Result<Vec<String>, Rule> {
        let mut kinds = Vec::new();
        if let Realized::Kind((name, _version)) = content.calling_kind() {
            kinds.push(name.to_owned());
        }
        kinds.extend(content.called_below(self.kinds())?.iter().map(|under| under.name().to_owned()));
        if let Realized::Kind(under) = content.transaction_kind_named() {
            kinds.push(under.name().to_owned());
        }
        match command.started() {
            Started::ByKind(initiated) => kinds.push(initiated.caused().kind().to_owned()),
            Started::ByOrigin => {
                if let Realized::Kind(under) = command.trigger_kind_named() {
                    kinds.push(under.name().to_owned());
                }
            }
        }
        if let Some(end) = KindEnd::read(content.action_facts())? {
            kinds.push(end.kind().to_owned());
        }
        Ok(kinds)
    }
}
