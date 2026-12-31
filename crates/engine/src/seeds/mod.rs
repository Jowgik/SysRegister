//! The sealers' seeds (design.md E5): each product's sealer signs with a key of its own, made from a 32-byte seed. The seeds live in a
//! database of their own, the secrets database, reached by its own login, which no product's front is given; no file holds one. The
//! host's agent writes a product's seed once, when it makes the product, and reads it each time it starts the product's sealer.
//!
//! The seed of a product's webhook key is not kept here: it is a sensitive fact of the key's own unit on the product's wall
//! (`webhook_key`, ADR 0014; founder, 2026-12-22: "ok."), read by `Walls::webhook_seed` alone.
//!
//! The statements are here because the engine is the one crate that sends them (`store::Prepared`): an insert and a select and nothing
//! else, so a seed kept is never replaced or removed. The connections are their caller's, the one owner of the login
//! (`control::servers::Servers`). No seed is held here: each read is wiped when its reader drops it.

pub mod allocation;
pub mod backup;
pub mod backup_key;
pub mod plan;
pub mod secret;
pub mod secret_column;
mod secret_row;
pub mod seed;
pub mod stands;
pub mod steps;
pub mod stopped;
pub mod webhook;
pub mod webhook_key;
pub mod webhook_waiting;

pub use plan::{PlanColumn, keep_plan, kept_plan};
pub use stopped::{Ordered, StopColumn, StopRow};
pub use secret::Secret;
pub use secret_column::SecretColumn;
pub(crate) use secret_row::{insert, select};
pub use seed::{keep, kept};
pub use steps::{migrate, migrations};
pub use webhook::WebhookColumn;
pub use webhook_key::{WEBHOOK_KEY_KIND, WEBHOOK_KEY_SEED, WebhookSeed};
