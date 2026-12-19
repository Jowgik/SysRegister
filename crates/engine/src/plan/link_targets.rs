//! The check of the units a start links to.

use crate::cause::Cause;
use crate::command::Content;
use crate::halt::Halt;
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::start::Standing;
use std::collections::BTreeMap;

impl Plan {
    /// The units a start names for a link of its kind (founder-rulings.md#place, 2026-12-01, his "yes" to point 5): each is a unit the act
    /// starts or one the wall holds, and of the kind the link declares, read from its start row (`Start::under`) or from the start the
    /// act makes. A unit no start of this wall holds is refused `LinkTargetUnknown`; one of another kind, `LinkTargetWrongKind`.
    pub(super) fn link_targets(command: &Content, existing: &Standing, wall: Uuid) -> Result<(), Halt> {
        // The units the act starts, each keyed by its id to the name of the kind it is started under.
        let started: BTreeMap<Uuid, &str> = command.starts().iter().map(|starting| (starting.unit(), starting.kind().name())).collect();
        for expanded in command.expansions() {
            let held = match started.get(&expanded.target()) {
                Some(kind) => (*kind).to_owned(),
                None => existing
                    .found(wall, expanded.target())
                    .map_err(|_unknown| Halt::Rule(Cause::Kind(crate::kind_rules::refusal::Rule::LinkTargetUnknown)))?
                    .under()
                    .name()
                    .to_owned(),
            };
            if held != expanded.kind() {
                return Err(Halt::Rule(Cause::Kind(crate::kind_rules::refusal::Rule::LinkTargetWrongKind)));
            }
        }
        Ok(())
    }
}
