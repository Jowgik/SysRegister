//! The publishing of a sealer's public key.

use super::key_name::name;
use crate::s3::{Kept, S3Heads, Unwritten};
use base::id::Uuid;
use ed25519_dalek::VerifyingKey;
use seal::refusal::Refusal;
use std::collections::BTreeSet;
use tokio::sync::Mutex;

/// `key` published for `wall` in `store`: written when its name holds nothing, taken when it holds `key`, and refused when it holds
/// anything else. A wall is added to `published` once its key is found, and is not asked of the store again by this process.
///
/// # Errors
/// `SealerKeyConflict` when the name holds another key; `PublishUnsettled` when another put of the name has not landed; the store's
/// own refusal of the write or the read.
pub(crate) async fn ensure(published: &Mutex<BTreeSet<Uuid>>, store: &S3Heads, wall: Uuid, key: &VerifyingKey) -> Result<(), Refusal> {
    if published.lock().await.contains(&wall) {
        return Ok(());
    }
    let bytes = key.to_bytes().to_vec();
    match store.written_once(name(wall), bytes.clone()).await {
        Ok(()) => {}
        Err(Unwritten::KeyTaken) => match store.first_written(&name(wall)).await? {
            Kept::Body(held) if held == bytes => {}
            Kept::Body(_another) => return Err(Refusal::SealerKeyConflict),
            Kept::Unwritten => return Err(Refusal::PublishUnsettled),
        },
        Err(Unwritten::Refused(refused)) => return Err(refused),
    }
    let _new = published.lock().await.insert(wall);
    Ok(())
}
