//! The seal of `Stateful`: the one way into a kind's facets, implemented by this crate's record-like kinds only and nameable
//! nowhere outside this crate.

/// A record-like kind's facets, read and grown.
pub trait Faceted {
    /// The kind's facets.
    fn facets(&self) -> &super::Facets;

    /// The kind's facets, to grow while the kind is declared.
    fn facets_mut(&mut self) -> &mut super::Facets;
}
