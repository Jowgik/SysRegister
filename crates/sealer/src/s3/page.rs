//! Which page of a key's versions is asked for.

use aws_sdk_s3::operation::list_object_versions::ListObjectVersionsOutput;

/// Which page of a key's versions the store is asked for: the first, or the one after the markers the last page gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// The first page: no markers.
    First,
    /// The page after the last one listed, by the store's next markers.
    After(Markers),
}

/// The store's next markers, as a truncated listing of a key's versions gave them: made only by `Markers::after` from that
/// listing, so no caller names a page the store did not give. The library holds each marker as an option, and the store is sent
/// them as it gave them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Markers {
    pub(super) key: Option<String>,
    pub(super) version: Option<String>,
}

impl Markers {
    /// The markers `listed` gives for the page after it.
    #[must_use]
    pub fn after(listed: &ListObjectVersionsOutput) -> Self {
        Self { key: listed.next_key_marker().map(String::from), version: listed.next_version_id_marker().map(String::from) }
    }
}
