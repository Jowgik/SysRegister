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

    /// The lost-keys path `Writer::staged` takes: a drawn key the service cannot write makes `persist` refuse once, the
    /// failure surfaces, and the key is not marked written, so a batch that meets the refusal is dropped unsent and no
    /// ciphertext is ever committed without its key.
    #[test]
    fn a_persist_that_refuses_surfaces_the_failure_and_leaves_the_drawn_key_pending() -> Result<(), String> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|refused| format!("{refused}"))?;
        runtime.block_on(async {
            let keys = Arc::new(MemoryKeys::new());
            let wall = base::id::issue();
            let _key = keys.found(wall).await.map_err(|refused| format!("{refused:?}"))?;
            let service: Arc<dyn KeyService> = keys.clone();
            let sheet = crate::sheet::Sheet::begin(wall, &service, 0).await.map_err(|refused| format!("{refused:?}"))?;
            let value = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
            let _sealed = sheet.wrap().seal(&value, b"secret").map_err(|refused| format!("{refused:?}"))?;
            if sheet.wrap().pending().map_err(|refused| format!("{refused:?}"))?.is_empty() {
                return Err(String::from("the seal drew no key to persist"));
            }
            keys.refuse_persist_once();
            if !matches!(service.persist(sheet.wrap()).await, Err(Refusal::WallKeyUnavailable)) {
                return Err(String::from("a refused persist did not surface the service's refusal"));
            }
            if sheet.wrap().pending().map_err(|refused| format!("{refused:?}"))?.is_empty() {
                return Err(String::from("a refused persist marked the drawn key written"));
            }
            Ok(())
        })
    }
}
