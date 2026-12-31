//! The reading of a wall's heads.

use super::body::parse_body;
use super::failed::failed;
use super::heads::S3Heads;
use super::held::Held;
use super::kept::Kept;
use super::key_names::{number_of, object_key, prefix};
use base::id::Uuid;
use seal::head::Latest;
use seal::refusal::Refusal;

impl S3Heads {
    /// The number of the wall's latest head, none when it has none. A key is listed whether its newest entry is a version or a
    /// delete marker, so a marker never hides a written head, and an entry listed with no key is refused: the wall has a head, so it
    /// is never answered as none.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached; `PublishVersionUnnamed` for a listed entry with no key;
    /// `HeadKeyUnreadable` for a key that names no head's number.
    pub(super) async fn latest_number(&self, wall: Uuid) -> Result<Latest, Refusal> {
        let listed = self.client.list_object_versions().bucket(&self.bucket).prefix(prefix(wall)).max_keys(1).send().await.map_err(|failure| failed(&failure))?;
        let key = match (listed.versions().first(), listed.delete_markers().first()) {
            (Some(version), Some(_) | None) => version.key(),
            (None, Some(marker)) => marker.key(),
            (None, None) => return Ok(Latest::Nothing),
        };
        number_of(wall, key.ok_or(Refusal::PublishVersionUnnamed)?).map(Latest::At)
    }

    /// The head written at `number` of `wall`: the first version of its key, the one written under the lock. A version put over
    /// it later, or a delete marker, is not read: what the store holds at a number is what was first written there.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached; `PublishVersionUnnamed` for a listed version with no id; the refusal
    /// of a head object that is not whole.
    pub async fn at(&self, wall: Uuid, number: i64) -> Result<Held, Refusal> {
        match self.first_written(&object_key(wall, number)?).await? {
            Kept::Unwritten => Ok(Held::Absent),
            Kept::Body(bytes) => Ok(Held::Present(parse_body(wall, number, &bytes)?)),
        }
    }
}
