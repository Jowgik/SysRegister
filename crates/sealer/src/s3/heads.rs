//! What a head store over S3 is.

use aws_sdk_s3::Client;
use base::id::Uuid;
use ed25519_dalek::VerifyingKey;
use seal::refusal::Refusal;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// A head store over an S3 bucket with Object Lock.
#[derive(Debug, Clone)]
pub struct S3Heads {
    pub(super) client: Client,
    pub(super) bucket: String,
    pub(super) retention: Duration,
    pub(super) key: VerifyingKey,
    /// The body bytes this store's `put_object` wrote since they were last drained (`drained_uploads`): the head store's own count of
    /// what the sealer uploaded, a meter of its own beside the gate's egress (founder, 2026-12-16: "keep them as separate count").
    /// Every clone counts into the one total, so a caller keeps a clone after the store is moved into its writer.
    uploaded: Arc<AtomicU64>,
    /// The walls whose sealer key this store found written under the wall's key name (`crate::publish`), shared by every clone, so a
    /// wall's key is asked of the store once a process.
    pub(super) published: Arc<tokio::sync::Mutex<std::collections::BTreeSet<Uuid>>>,
}

impl S3Heads {
    /// A store over `bucket` reached by `client`, which the caller made: a client for a store that is not the environment's.
    #[must_use]
    pub fn over(client: Client, bucket: String, retention: Duration, key: VerifyingKey) -> Self {
        Self { client, bucket, retention, key, uploaded: Arc::new(AtomicU64::new(0)), published: crate::publish::none_published() }
    }

    /// The body bytes this store and every clone of it uploaded since the last drain, the count then starting again from none: each
    /// byte is handed out once. A put the store refused, or one whose key was taken, wrote nothing and counted nothing.
    #[must_use]
    pub fn drained_uploads(&self) -> u64 {
        self.uploaded.swap(0, Ordering::AcqRel)
    }

    /// `written` more bytes counted as uploaded.
    ///
    /// # Errors
    /// `CountBeyondRange` when the total does not fit a u64; the total is then left as it was.
    pub(super) fn counted(&self, written: u64) -> Result<(), Refusal> {
        match self.uploaded.try_update(Ordering::AcqRel, Ordering::Acquire, |held| held.checked_add(written)) {
            Ok(_before) => Ok(()),
            Err(_held) => Err(Refusal::CountBeyondRange),
        }
    }

    /// The sealer's public key the store takes heads under.
    #[must_use]
    pub const fn key(&self) -> VerifyingKey {
        self.key
    }
}
