//! The operations routes (ADR 0005 sections 4 to 8; founder-rulings.md 2026-11-26 "yes"): the counter class of every route,
//! the time and the refusal words the wall's acts are shown by (read in pages by `crate::acts_page`), its webhook endpoints, its readiness runs, its export and its verify check. Every route is a signed wall request: its
//! `jowgik-proof` header carries a `ProofBody` over `Asked::request`'s hash of the method, the target and the body's exact
//! bytes, proven against the wall's key set as every signed read is. Webhook endpoints and deliveries are kept in the wall's
//! environment database (`crate::webhooks::Store`) and readiness runs in the sandbox database (`stored_run::StoredRun`), each an
//! append-only kept table (founder, 2026-12-17: "we should not use file."); they never keep state in a file, in memory or in a
//! temporary folder. A ledger append failure is written to the error stream and never changes a reply.

pub mod counted;
mod counted_of;
pub mod empty_body;
mod export_bodies;
mod readiness_add;
mod readiness_bodies;
pub mod readiness_import;
mod readiness_list;
mod run_shown;
pub mod said;
mod signed;
pub mod stored_run;
mod utc;
mod verify_add;
mod verify_bodies;
mod webhook_add;
mod webhook_answers;
mod webhook_bodies;
mod webhook_enable;
mod webhook_keys_moved;
mod webhook_shaping;
mod webhooks_list;

pub use counted::Counted;
pub(crate) use counted_of::counted_of;
pub use empty_body::EmptyBody;
pub use export_bodies::{ExportAnswer, ExportKindAnswer};
pub use readiness_bodies::{CheckAnswer, ReadinessBody, ReadinessRunAnswer, ReadinessRunsAnswer};
pub(crate) use said::SaidWords;
pub(crate) use signed::signed_received;
pub use stored_run::StoredRun;
pub(crate) use utc::parse_utc;
pub use verify_bodies::{VerifyAnswer, VerifyBody};
pub use webhook_bodies::{DeliveryAnswer, WebhookAnswer, WebhookBody, WebhooksAnswer};
