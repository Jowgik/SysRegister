//! The kinds of a wall with one more version in force.

use crate::Pinned;
use crate::refusal::Refusal;
use crate::shelf::body::Body;
use crate::shelf::in_force::Shelf;
use crate::shelf::version::Version;

impl<B: Body> Shelf<B> {
    /// These kinds with `body` in force under `name`, and the version it took. `self` is left as it was, so a caller judges
    /// the new version before it holds it.
    ///
    /// # Errors
    /// The refusal of the name or of the version count, or `Unsatisfiable` of a body no act could realize.
    pub fn declared(&self, name: &str, body: B) -> Result<(Self, Version<B>), Refusal> {
        body.satisfiable()?;
        let version = Version { pinned: Pinned::of(name, self.next_of(name)?)?, body };
        let mut in_force = self.in_force.clone();
        let _before = in_force.insert(version.name().to_owned(), version.clone());
        Ok((Self { wall: self.wall, in_force }, version))
    }

    /// These kinds with `version` in force under its own name and number, as a wall holds a version it moved to: the project numbered
    /// it, and a move may skip versions (design.md 4.7), so the shelf keeps the number the version has and numbers nothing. The version
    /// passed its body's check where it was made (`declared` or `stored`, its only makers). `self` is left as it was.
    #[must_use]
    pub fn moved(&self, version: Version<B>) -> Self {
        let mut in_force = self.in_force.clone();
        let _before = in_force.insert(version.name().to_owned(), version);
        Self { wall: self.wall, in_force }
    }
}
