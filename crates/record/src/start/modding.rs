//! Whether a unit carries its own mod.

use super::modded::Modded;
use crate::refusal::Refusal;

/// Whether a unit carries its own mod of the kind it is realized under: none, or its mod.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modding {
    /// The unit is realized under the kind as it is.
    Unmodded,
    /// The unit's own mod of the kind.
    Modded(Modded),
}

// Each mod case's number, as a stored command holds it: given once, read back by `ModdingCase::from_number`.
base::numbered!(data Modding, number, ModdingCase, Refusal::ModdingUnknown, Modding::Unmodded = 1 as Unmodded, Modding::Modded(_) = 2 as Modded);
