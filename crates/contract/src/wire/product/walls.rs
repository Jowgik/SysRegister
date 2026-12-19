//! Says which walls a product's creation founds.

use crate::wire::product::founded::Founded;

/// The walls a product's creation founds.
#[derive(Debug)]
pub enum Walls {
    /// The product is recorded with its name and organization and no wall is founded: the platform wall's record of a product whose
    /// walls its own engine founds.
    Recorded,
    /// The product is founded with its project wall, and its live and sandbox walls when the request carries them.
    Founded(Box<Founded>),
}
