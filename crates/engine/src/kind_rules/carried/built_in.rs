//! Declares the attributes of a carried version, built in for every wall.

use crate::declaration::fact::{FactDeclarationRow, StatedLimits};
use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::attributes::Carrying;
use crate::kind_rules::carried::version::Carried;
use base::id::Uuid;
use base::mark::Read;
use unit::shelf::Class;

/// The bytes of an id: the project is stated as its sixteen bytes, never as text.
const ID_BYTES: i64 = 16;
/// The most a version number states.
const NUMBER_MOST: i64 = 1_000_000_000;

impl Carried {
    /// The seven declarations the engine holds for the wall so that its acts can carry a version, with no act to declare them. They
    /// are of these constants and limits alone, so they are no row and no second source (`Memory::terms` reads them beside the
    /// wall's own). The act number and the class number are held to the numbers their cases have (`Act`, `Class`).
    ///
    /// # Errors
    /// The record unit's refusal of a line, or the declaration's of a limit.
    pub fn built_in(wall: Uuid, first_line: i64) -> Result<Vec<FactDeclarationRow<Read>>, crate::declaration::refusal::FactRefusal> {
        // The most a carried text or bytes holds: the abstract unit's one limit of a value (`text::LIMIT`, `blob::LIMIT`).
        let text_most = i64::try_from(base::text::LIMIT).map_err(|_too_large| crate::declaration::refusal::FactRefusal::LimitOutOfType)?;
        let bytes_most = i64::try_from(base::blob::LIMIT).map_err(|_too_large| crate::declaration::refusal::FactRefusal::LimitOutOfType)?;
        let text = StatedLimits::text(1, text_most, crate::declaration::format::first());
        let id = StatedLimits::bytes(ID_BYTES, ID_BYTES);
        let version = StatedLimits::number(1, NUMBER_MOST);
        let class = StatedLimits::number(Class::LOWEST, Class::HIGHEST);
        let bytes = StatedLimits::bytes(1, bytes_most);
        let act = StatedLimits::number(Act::Declared.number(), Act::Moved.number());
        Carrying::each()
            .zip(first_line..)
            .map(|(carrying, line)| {
                let stated = match carrying {
                    Carrying::Act => &act,
                    Carrying::Project => &id,
                    Carrying::Name => &text,
                    Carrying::Version => &version,
                    Carrying::Class => &class,
                    Carrying::Body | Carrying::Declaring => &bytes,
                };
                FactDeclarationRow::<Read>::stored(wall, wall, line, carrying.attribute(), stated)
            })
            .collect()
    }
}
