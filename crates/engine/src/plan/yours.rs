//! The individual wall: who may change what an agent owns.

use crate::cause::Cause;
use crate::command::{Content, Starting};
use crate::halt::Halt;
use crate::memory::{Memory, Owner};
use crate::plan::group::Group;
use crate::plan::whole::Plan;
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use record::start::Standing;
use std::collections::BTreeSet;
use transaction::Transaction;

impl Plan {
    /// The individual wall (docs/design/individual-wall.md): inside one wall, the units and nodes an agent owns are changed only
    /// by that agent or by an agent it gave authority to. A unit the act lowers by a path, or restates by a fact, must be one
    /// `agent` acts for (`Memory::acts_for`), unless the act itself starts it; a node whose members or facts the act changes
    /// must be owned by `agent`, unless the act itself begins it. A path into a unit changes no right of its owner, so a unit
    /// a path only raises is not asked.
    pub(super) fn yours(memory: &Memory, agent: Uuid, command: &Content, transaction: &Transaction<crate::cause::Cause, base::mark::Lent>, existing: &Standing, groups: &[Group], node_groups: &[Group]) -> Result<(), Halt> {
        let lowered = transaction.nets()?.lowered();
        let changed = groups.iter().map(|group| group.id);
        let wall = transaction.header().wall();
        let started: BTreeSet<Uuid> = command.starts().iter().map(Starting::unit).collect();
        // A unit the act starts is its own to change; every other unit has a start, or is refused with the start's refusal whole
        // (`UnitUnknown`), and is one the agent acts for.
        for unit in lowered.into_iter().chain(changed).filter(|unit| !started.contains(unit)) {
            let _start = existing.found(wall, unit).map_err(Halt::from)?;
            if !memory.acts_for(agent, unit) {
                return Err(Halt::from(RecordRefusal::UnitNotYours));
            }
        }
        // A node whose facts the act changes is a unit of its Membership kind (design.md section 3): its owner or an agent its owner
        // gave authority (`acts_for`) changes them. Its members change by its owner alone. A node the act begins has no owner yet.
        for group in node_groups {
            match memory.owner(group.id) {
                Owner::Agent(owner) if owner != agent && !memory.acts_for(agent, group.id) => return Err(Halt::Rule(Cause::of_node(NodeRefusal::NodeNotYours))),
                Owner::Agent(_) | Owner::Unheld => {}
            }
        }
        // A grant node is given by its owner and by any agent that is a current member of it (holds its grant) and holds Join:
        // such a join gives only the grant that agent already holds, which the gate held within its own grants (ADR 0009).
        // Every other node's members change by its owner alone (docs/design/individual-wall.md).
        let held = memory.held_by(agent);
        for (_member, node, step) in command.links().steps() {
            let granting = matches!(step, node::change::Step::Join) && held.contains_key(&node);
            match memory.owner(node) {
                Owner::Agent(owner) if owner != agent && !granting => return Err(Halt::Rule(Cause::of_node(NodeRefusal::NodeNotYours))),
                Owner::Agent(_) | Owner::Unheld => {}
            }
        }
        Ok(())
    }
}
