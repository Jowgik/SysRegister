//! Keeps what an act wrote.

use super::node_rows::NodeRows;
use super::whole::Memory;
use crate::acts::{Asked, Recorded};
use crate::declaration::Declarations;
use crate::declaration::fact::CheckedFact;
use crate::kind_rules::kinds::WallKinds;
use crate::refusal::Refusal;
use action::act::Act;
use base::id::Uuid;
use base::mark::Read;
use node::member::Member;
use record::state::Version;
use trigger::Proven;
use trigger::key::{KeyEndRow, KeyRow};

impl Memory {
    /// Keeps what an act wrote: the grant nodes it began and its nodes' versions. Its membership changes are already held
    /// by `absorb`, before the act was written.
    pub fn keep(&mut self, act: &Act<crate::cause::Cause, CheckedFact>, grants: &[crate::grant::Row]) {
        for row in grants {
            let _first = self.grants.insert(row.node(), row.kept());
        }
        let _trigger = self.atoms.insert(Member::Trigger(act.trigger().id()));
        let _action = self.atoms.insert(Member::Action(act.action().id()));
        let _transaction = self.atoms.insert(Member::Transaction(act.transaction().header().id()));
        let _act_node = self.act_nodes.insert(act.node().header().id());
        for node in std::iter::once(act.node()).chain(act.nodes()) {
            let header = node.header().kept();
            let _owned = self.owners.insert(header.id(), act.trigger().agent());
            let _by = self.agents.insert(act.transaction().header().id(), act.trigger().agent());
            self.keep_header(header);
            self.keep_state(node.state());
        }
        for state in act.changed() {
            self.keep_state(state);
        }
    }

    /// Keeps a node's version an act wrote, with its fact rows.
    fn keep_state(&mut self, state: &node::State<CheckedFact>) {
        let rows = self.node_rows.entry(state.version().node()).or_insert_with(NodeRows::none);
        rows.versions.push(state.version().kept());
        for row in state.fact_rows() {
            rows.add_fact(row.kept());
        }
    }

    /// Keeps what an applied plan wrote: its starts, the last fact of each attribute it stated, the holdings it left and the
    /// version each unit now has. Rows are in the order the plan made them, so a later row of a unit and attribute replaces an
    /// earlier one.
    pub fn keep_rows(&mut self, starts: &[record::start::Start], facts: &[record::fact::FactRow], holdings: &[record::value::HoldingRow], versions: &[Version]) {
        for start in starts {
            self.keep_start(start.kept());
        }
        for row in facts {
            self.keep_fact(row.kept());
        }
        for row in holdings {
            let _earlier = self.holdings.insert((row.unit(), row.measure()), row.holding());
            let _first = self.measured.entry(row.measure()).or_insert_with(|| row.kept());
        }
        for version in versions {
            let _earlier = self.versions.insert(version.unit(), Ok(version.clone()));
        }
    }

    /// Keeps the owner of each unit an applied act of `agent` started.
    pub fn keep_owner(&mut self, agent: Uuid, starts: &[record::start::Start]) {
        for start in starts {
            let _owned = self.owners.insert(start.unit(), agent);
        }
    }

    /// Keeps a trigger the writer wrote: the act it began, or its repeat row.
    ///
    /// # Errors
    /// The trigger's operation key check, a refused operation transition or an unproven outcome, as `Used::spend` gives them.
    pub fn spend(&mut self, trigger: &Proven, recorded: Recorded) -> Result<(), Refusal> {
        self.used.spend(trigger.id(), trigger.origin(), trigger.custom(), Asked::of(trigger), recorded, trigger.time())
    }

    /// Keeps the kinds a declaration made in force, the units of each unique mark as those kinds mark them, and the counts of the nodes'
    /// members as those kinds read their states.
    ///
    /// # Errors
    /// The refusal of `count_again`.
    pub fn keep_kinds(&mut self, kinds: WallKinds) -> Result<(), Refusal> {
        self.kinds = kinds;
        self.mark_again();
        self.count_again()
    }

    /// Keeps the key rows and end rows an act wrote, the first key of a founding included.
    pub fn keep_keys(&mut self, (rows, ends): (Vec<KeyRow<Read>>, Vec<KeyEndRow<Read>>)) {
        self.key_rows.extend(rows);
        self.key_ends.extend(ends);
    }

    /// Keeps what an applied act declared and ended.
    pub fn keep_declarations(&mut self, made: &Declarations) {
        self.declared.keep(made);
    }
}
