//! The sealers' seeds (design.md E5): each product's sealer signs with a key of its own, made from a 32-byte seed. The seeds live in a
//! database of their own, the secrets database, reached by its own login, which no product's front is given; no file holds one. The
//! host's agent writes a product's seed once, when it makes the product, and reads it each time it starts the product's sealer. The
//! seeds of a product's webhook keys are kept here too, one row for each key (`keep_webhook`, ADR 0014).
//!
//! The statements are here because the engine is the one crate that sends them (`store::Prepared`): an insert and a select and nothing
//! else, so a seed kept is never replaced or removed. The connections are their caller's, the one owner of the login
//! (`control::servers::Servers`). No seed is held here: each read is wiped when its reader drops it.

pub mod secret;
pub mod secret_column;
mod secret_row;
pub mod seed;
pub mod steps;
pub mod webhook;

pub use secret::Secret;
pub use secret_column::SecretColumn;
pub(crate) use secret_row::{insert, select};
pub use seed::{keep, kept};
pub use steps::{migrate, migrations};
pub use webhook::{WebhookColumn, keep_webhook, kept_webhook};
