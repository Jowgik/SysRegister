//! Where the front keeps its service files.

use crate::Front;
use contract::service::Refusal as ServiceRefusal;
use contract::webhook;
use std::path::PathBuf;

/// The service folder of the front's product folder, `<SREG_PRODUCT_DIR>/service`: `FolderUnset` when the front holds none.
pub(super) fn service_dir(front: &Front) -> Result<PathBuf, ServiceRefusal> {
    match &front.product_dir {
        Some(dir) => Ok(dir.join(webhook::SERVICE)),
        None => Err(ServiceRefusal::FolderUnset),
    }
}
