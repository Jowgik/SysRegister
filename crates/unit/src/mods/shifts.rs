//! The classes of kind whose mod reports what it does.

use crate::mods::change::Change;
use crate::shelf::Body;
use std::collections::BTreeSet;

/// A class of kind whose mod reports what it does to the kind.
pub trait Shifts: Body {
    /// What `self`, a mod's body, does to `base`, the body of the kind it modifies.
    fn shift(&self, base: &Self) -> BTreeSet<Change>;
}
