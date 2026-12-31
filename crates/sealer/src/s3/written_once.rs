//! The one write of an object.

use super::heads::S3Heads;
use super::unwritten::Unwritten;
use aws_sdk_s3::primitives::{ByteStream, DateTime};
use aws_sdk_s3::types::ObjectLockMode;
use base::time::{Clock as _, System};
use seal::refusal::Refusal;

impl S3Heads {
    /// `body` written at `key` once: the store refuses a key that exists (`If-None-Match: *`), and the object carries Object Lock in
    /// compliance mode for this store's retention, so no one replaces or deletes it before its retention ends. The bytes written are
    /// counted as uploaded. The one write of an object, for a head and for a sealer key alike.
    ///
    /// # Errors
    /// `KeyTaken` when the key exists or another put for it is in flight; `Refused` with `CountBeyondRange` when the retention or the
    /// count does not fit, or with the store's own refusal.
    pub(crate) async fn written_once(&self, key: String, body: Vec<u8>) -> Result<(), Unwritten> {
        let retain_until = DateTime::from(System::of().now().checked_add(self.retention).ok_or(Unwritten::Refused(Refusal::CountBeyondRange))?);
        let written = u64::try_from(body.len()).map_err(|_beyond| Unwritten::Refused(Refusal::CountBeyondRange))?;
        let sent = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(ByteStream::from(body))
            .if_none_match("*")
            .object_lock_mode(ObjectLockMode::Compliance)
            .object_lock_retain_until_date(retain_until)
            .send()
            .await;
        match sent {
            Ok(_written) => self.counted(written).map_err(Unwritten::Refused),
            Err(failure) => Err(Unwritten::of(&failure)),
        }
    }
}
