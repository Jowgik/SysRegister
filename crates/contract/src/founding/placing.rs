//! Is whose Agent kind a founding carries.

use base::id::Uuid;
use engine::kind_rules::declaring::Declaring;

/// Whose Agent kind a wall's founding carries: its own, or the project's (design.md 4.7: "a project's walls share its kind definitions").
/// A wall belongs to the one project its first carried version names (`WallKinds::moved`), so a wall that is to move to its project's kinds
/// is founded under the project: its founding moves to the project's Agent kind by the project's sealed declaring act of it.
#[derive(Debug)]
pub enum Placing {
    /// The wall is its own project.
    Itself,
    /// The wall is of `project`, whose declaring act of its Agent kind is `declaring`.
    Under { project: Uuid, declaring: Box<Declaring> },
}
