//! Names why the judge refuses a mod.

use crate::kind_rules::refusal::Rule;
use unit::mods::ModRefusal;

/// Why the judge refuses a mod: a cause of the kind rules, or one of the mod's own (`ModRefusal`), each with its own code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmodded {
    /// A rule of the kinds refused the mod: its class, its body, its version or its kind.
    Rule(Rule),
    /// A cause of the mod's own: it changes nothing, or it breaks the unit it is stated for.
    Mod(ModRefusal),
}

impl Unmodded {
    /// The cause's code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Rule(rule) => rule.code(),
            Self::Mod(own) => own.code(),
        }
    }
}
