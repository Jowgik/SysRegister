//! The generic unit kinds an act that names no kind of its own is realized under.

use crate::records::describes::Describes;
use crate::records::sensitivity::Sensitivity;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What a generic unit kind of an atom describes, shipped in the crates (design.md section 4, "Generic unit kinds"): no attribute.
static NAMES_NONE: BTreeMap<Uuid, Sensitivity> = BTreeMap::new();

/// The generic unit kind of the action, transaction and trigger atoms, under which an act that names no kind of its own is
/// realized (design.md section 4, "Generic unit kinds"; founder-rulings.md, 2026-11-19, "make engine strict."). Each describes no
/// attribute, so a fact stated under it is refused by `Describes::describes`, the one home of that check for every kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Generic {
    /// The generic Operation kind of the action atom.
    Operation,
    /// The generic Transaction kind of the transaction atom.
    Transaction,
    /// The generic Trigger kind of the trigger atom.
    Trigger,
}

impl Generic {
    /// The name of the generic kind, the one home of the three names the engine realizes an act that names no kind of its own
    /// under: its class's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Operation => "Operation",
            Self::Transaction => "Transaction",
            Self::Trigger => "Trigger",
        }
    }
}

impl Describes for Generic {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        match self {
            Self::Operation | Self::Transaction | Self::Trigger => &NAMES_NONE,
        }
    }
}
