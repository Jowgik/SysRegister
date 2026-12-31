//! The declarations a command's facts and paths name.

use crate::cause::Cause;
use crate::command::{Content, FactAsk};
use crate::declaration::Terms;
use crate::memory::Memory;
use crate::plan::group::Group;
use crate::plan::whole::Plan;
use base::id::Uuid;

impl Plan {
    /// The declarations that stand for the attributes the command's facts name and the measures its paths name, read once.
    pub(super) fn terms_for(memory: &Memory, wall: Uuid, command: &Content, groups: &[Group], node_groups: &[Group]) -> Result<Terms, Cause> {
        let mut attributes: Vec<Uuid> = Vec::new();
        let mut measures: Vec<Uuid> = Vec::new();
        for starting in command.starts() {
            attributes.extend(starting.facts().iter().map(FactAsk::attribute));
        }
        for group in groups.iter().chain(node_groups) {
            attributes.extend(group.facts.iter().map(FactAsk::attribute));
        }
        measures.extend(command.moves().iter().map(record::path::Move::measure));
        attributes.sort();
        attributes.dedup();
        measures.sort();
        measures.dedup();
        memory.terms(wall, &attributes, &measures)
    }
}
