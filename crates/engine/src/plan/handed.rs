//! The check of the existing units a call is handed.

use crate::cause::Cause;
use crate::command::{Content, Realized};
use crate::halt::Halt;
use crate::kind_rules::act_plan::Pinning;
use crate::memory::Memory;
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use record::start::Standing;

impl Plan {
    /// The existing units a call's unit arguments name (founder, 2026-11-19, atoms-and-units: an operation may declare a unit parameter
    /// typed by a unit kind): each is held to what its parameter declares, no default and no fallback. A parameter whose kind is not in
    /// force, or is no kind of units or nodes, is refused with `UnitOfNoKindInForce`. A unit no start row of this wall holds (the id of
    /// another wall's unit is such an id) is refused with the start's own refusal, `UnitUnknown`; the kind is read from the unit's start
    /// row only (`Start::under`), and another kind than the declared one is refused with `UnitArgumentWrongKind`; and the call's agent
    /// must act for it (`Memory::acts_for`), or the call is refused with `UnitNotYours`, whatever the steps do with the unit.
    /// A parameter that declares a membership kind takes a node (design.md section 3: a node is a unit of the Membership kind): its
    /// kind is read from its node row (`pin_of`), and an id no row of this wall pins is refused with `UnitArgumentUnknown` the same way.
    pub(super) fn handed(memory: &Memory, agent: Uuid, command: &Content, existing: &Standing, wall: Uuid) -> Result<(), Halt> {
        let unknown = || Halt::Rule(Cause::Kind(crate::kind_rules::refusal::Rule::UnitArgumentUnknown));
        let handed = match command.handed_kinds(memory.kinds()).map_err(|rule| Halt::Rule(Cause::Kind(rule)))? {
            Realized::Kind(handed) => handed,
            Realized::Generic => return Ok(()),
        };
        let no_kind = || Halt::Rule(Cause::Kind(crate::kind_rules::refusal::Rule::UnitOfNoKindInForce));
        for (unit, kind) in handed {
            // The kind a parameter declares is in force and is a kind of units or of nodes, or the call is refused `UnitOfNoKindInForce`.
            let under = match crate::timed::Target::of(memory.kinds().in_force(kind).ok_or_else(no_kind)?) {
                crate::timed::Target::Node => match crate::kind_rules::act_plan::Standing::pin_of(memory, unit) {
                    Pinning::Under(pin) => pin.name().to_owned(),
                    Pinning::GrantNode | Pinning::UnknownUnit => return Err(unknown()),
                },
                // A unit with no start of this wall is refused with the start's own refusal, whole (`UnitUnknown`).
                crate::timed::Target::Unit => existing.found(wall, unit).map_err(Halt::from)?.under().name().to_owned(),
                crate::timed::Target::Unitless => return Err(no_kind()),
            };
            if under != kind {
                return Err(Halt::Rule(Cause::Kind(crate::kind_rules::refusal::Rule::UnitArgumentWrongKind)));
            }
            if !memory.acts_for(agent, unit) {
                return Err(Halt::from(RecordRefusal::UnitNotYours));
            }
        }
        Ok(())
    }
}
