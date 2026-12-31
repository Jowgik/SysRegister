//! Arms one refused persist for a test.

use crate::keys::in_memory::MemoryKeys;
use std::sync::atomic::Ordering;

#[cfg(feature = "memory-keys")]
impl MemoryKeys {
    /// Make the next `persist` refuse once, as a service that cannot be reached: the lost-keys path a memory service never
    /// took, since its map is its database (`Writer::staged` maps the refusal to a failed batch, dropped unsent).
    pub fn refuse_persist_once(&self) {
        self.refuse_persist.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::identity::ValueId;
    use crate::keys::service::KeyService;
    use crate::refusal::Refusal;
    use std::sync::Arc;
    use support::failure::{Failure, same};

    /// The lost-keys path `Writer::staged` takes: a drawn key the service cannot write makes `persist` refuse once, the
    /// failure surfaces, and the key is not marked written, so a batch that meets the refusal is dropped unsent and no
    /// ciphertext is ever committed without its key.
    #[test]
    fn a_persist_that_refuses_surfaces_the_failure_and_leaves_the_drawn_key_pending() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let keys = Arc::new(MemoryKeys::new());
            let wall = base::id::issue();
            let _key = keys.found(wall).await?;
            let service: Arc<dyn KeyService> = keys.clone();
            let sheet = crate::sheet::Sheet::begin(wall, &service, 0).await?;
            let value = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
            let _sealed = sheet.wrap().seal(&value, b"secret")?;
            same("the seal draws no key to persist", &sheet.wrap().pending()?.is_empty(), &false)?;
            keys.refuse_persist_once();
            same("a refused persist, by the service's refusal", &service.persist(sheet.wrap()).await, &Err(Refusal::WallKeyUnavailable))?;
            same("a refused persist marks the drawn key written", &sheet.wrap().pending()?.is_empty(), &false)
        })
    }
}
