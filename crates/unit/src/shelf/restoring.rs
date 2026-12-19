//! The kinds a wall's history rebuilds.

use crate::refusal::Refusal;
use crate::shelf::body::Body;
use crate::shelf::in_force::Shelf;
use crate::shelf::version::Version;
use base::id::Uuid;

impl<B: Body> Shelf<B> {
    /// The kinds a wall's history rebuilds from the rows its acts declared: each row its class number, name, version and body bytes, read
    /// back by this class's own body, then restored as `restored` does.
    ///
    /// # Errors
    /// `ClassMismatch` for a row of another class, the refusal of a row, or `VersionGap`.
    pub fn restored_from(wall: Uuid, rows: &[(i64, String, i64, Vec<u8>)]) -> Result<Self, Refusal> {
        let mut versions = Vec::with_capacity(rows.len());
        for (class, name, version, body) in rows {
            versions.push(Version::<B>::stored(*class, name, *version, body)?);
        }
        Self::restored(wall, versions)
    }

    /// The body of `restored_from`, never a door of its own. The kinds a wall's history rebuilds: every version declared, in any order, each kind's versions 1, 2, 3 and so on with
    /// none missing, the last of each in force.
    ///
    /// # Errors
    /// `VersionGap` when a kind's versions are not consecutive from 1.
    fn restored(wall: Uuid, mut versions: Vec<Version<B>>) -> Result<Self, Refusal> {
        versions.sort_by(|left, right| left.pinned.cmp(&right.pinned));
        let mut shelf = Self::of(wall);
        for each in versions {
            if shelf.next_of(each.name())? != each.version() {
                return Err(Refusal::VersionGap);
            }
            let _before = shelf.in_force.insert(each.name().to_owned(), each);
        }
        Ok(shelf)
    }
}
