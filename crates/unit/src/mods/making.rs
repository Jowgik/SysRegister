//! The one door to a new mod.

use crate::mods::ModRefusal;
use crate::mods::shifted::Shifted;
use crate::mods::shifts::Shifts;
use crate::mods::unit_mod::Mod;
use crate::shelf::Version;

impl<B: Shifts> Mod<B> {
    /// The mod of `base`, the version of the kind in force, that holds the unit to `body`: the one door to a new mod. Refused when
    /// no act could realize the body, and when it changes nothing: it adds, tightens and loosens nothing, so the unit it would hold
    /// is held as its kind holds it and an act that states it writes nothing (the 2026-11-14 ruling: a restatement that changes
    /// nothing writes no version).
    ///
    /// # Errors
    /// `Kind` with `Unsatisfiable`, or the more particular refusal of the class, for a body no act could realize; `ChangesNothing`.
    pub fn of(base: &Version<B>, body: B) -> Result<Self, ModRefusal> {
        body.satisfiable()?;
        let made = Self { kind: base.pinned().clone(), body };
        if made.shift(base)?.is_none() { Err(ModRefusal::ChangesNothing) } else { Ok(made) }
    }
}
