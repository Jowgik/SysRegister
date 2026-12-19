//! The one maker of a unit.

use crate::Unit;
use crate::shelf::body::Body;
use crate::shelf::version::Version;

impl<B: Body> Version<B> {
    /// `atom` realized with this kind: the one maker of a unit.
    #[must_use]
    pub fn realize<A>(&self, atom: A) -> Unit<A> {
        Unit { atom, kind: self.pinned.clone() }
    }
}
