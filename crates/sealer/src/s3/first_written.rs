//! The one read of a written object.

use super::failed::failed;
use super::heads::S3Heads;
use super::kept::{Earliest, Kept};
use super::page::{Markers, Page};
use seal::refusal::Refusal;

impl S3Heads {
    /// The body first written at `key`, the version written under the lock: a version put over it later, or a delete marker, is not
    /// read. The one read of a written object, for a head and for a sealer key alike.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached; `PublishVersionUnnamed` for a listed version with no id;
    /// `PublishBodyUnreadable` when the body cannot be read whole.
    pub(crate) async fn first_written(&self, key: &str) -> Result<Kept, Refusal> {
        // Versions are listed newest first: the last one listed is the first written.
        let mut first = Earliest::Unlisted;
        let mut listing = Page::First;
        loop {
            let asked = self.client.list_object_versions().bucket(&self.bucket).prefix(key);
            let asked = match listing {
                Page::First => asked,
                // The markers are the store's own, as its last page gave them: the library holds each as an option.
                Page::After(markers) => asked.set_key_marker(markers.key).set_version_id_marker(markers.version),
            };
            let page = asked.send().await.map_err(|failure| failed(&failure))?;
            for version in page.versions().iter().filter(|version| version.key() == Some(key)) {
                first = match version.version_id() {
                    Some(id) => Earliest::Version(id.to_owned()),
                    // A version is listed, so the key holds one: it is never answered as none listed.
                    None => return Err(Refusal::PublishVersionUnnamed),
                };
            }
            if page.is_truncated() == Some(true) {
                listing = Page::After(Markers::after(&page));
            } else {
                break;
            }
        }
        match first {
            Earliest::Unlisted => Ok(Kept::Unwritten),
            Earliest::Version(version) => {
                let object = self.client.get_object().bucket(&self.bucket).key(key).version_id(version).send().await.map_err(|failure| failed(&failure))?;
                let bytes = object.body.collect().await.map_err(|_unread| Refusal::PublishBodyUnreadable)?.into_bytes();
                Ok(Kept::Body(bytes.to_vec()))
            }
        }
    }
}
