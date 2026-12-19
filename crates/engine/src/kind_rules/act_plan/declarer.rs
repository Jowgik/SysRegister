//! Names the declaration a unique fact belongs to.

use record::start::Under;

/// The declaration a unique fact belongs to: one mark, one domain. A mark the kind declares binds every unit of the kind; a mark a
/// unit's mod declares binds that unit's own version of the kind, its sealed mod body among what makes the version (founder,
/// 2026-11-30: "a kind's unique mark binds the kind; a unit's mod that marks a fact unique binds that unit alone."). A claim names
/// its declarer, so no key can bind a mod's mark to the kind alone.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Declarer {
    /// A mark the kind declares: every unmodded unit the kind names.
    Kind(String),
    /// A mark the unit's own mod declares: the version of the kind the unit is realized under, its mod's body among it.
    Unit(Under),
}

impl Declarer {
    /// The declarer of the mark a unit realized under `pin` is held to: the kind for an unmodded unit, or the unit's own version of
    /// the kind when the unit's mod declares it.
    #[must_use]
    pub fn of(pin: &Under) -> Self {
        match pin.modding() {
            record::start::Modding::Unmodded => Self::Kind(pin.name().to_owned()),
            record::start::Modding::Modded(_) => Self::Unit(pin.clone()),
        }
    }

    /// The name of the kind the declarer's units are pinned to.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Kind(name) => name,
            Self::Unit(under) => under.name(),
        }
    }
}
