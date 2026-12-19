//! Names the file that holds a product's webhook store.

use std::path::{Path, PathBuf};

/// The folder of a product's folder (`SREG_PRODUCT_DIR`) that holds the front's service files.
pub const SERVICE: &str = "service";

/// The service file that holds a product's webhook endpoints and deliveries, one `WebhookLine` a line.
pub const FILE: &str = "webhooks.jsonl";

/// The webhook store of the product whose folder is `product`: `<product>/service/webhooks.jsonl`.
#[must_use]
pub fn file(product: &Path) -> PathBuf {
    product.join(SERVICE).join(FILE)
}
