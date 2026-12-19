//! The operations routes (ADR 0005 sections 4 to 8; founder-rulings.md 2026-11-26 "yes"): the counter class of every route,
//! the time and the refusal words the wall's acts are shown by (read in pages by `crate::acts_page`), its webhook endpoints, its readiness runs, its export and its verify check. Every route is a signed wall request: its
//! `jowgik-proof` header carries a `ProofBody` over `Asked::request`'s hash of the method, the target and the body's exact
//! bytes, proven against the wall's key set as every signed read is. The service files are typed append-only JSON lines
//! under `<SREG_PRODUCT_DIR>/service/`; when that setting is absent the routes refuse JG1900, and a file that is not written or read
//! is refused with its own cause and the error it met (`contract::service::Refusal`, JG1901 to JG1906); they never keep state in
//! memory or a temporary folder. A ledger append failure is written to the error stream and never
//! changes a reply.

mod append_line;
pub mod counted;
mod counted_of;
mod export_bodies;
mod read_lines;
mod readiness_add;
mod readiness_bodies;
mod readiness_list;
mod run_shown;
mod said;
mod service_dir;
mod signed;
pub mod stored_run;
mod utc;
mod verify_add;
mod verify_bodies;
mod webhook_add;
mod webhook_bodies;
mod webhooks_list;

pub use counted::Counted;
pub(crate) use counted_of::counted_of;
pub use export_bodies::{ExportAnswer, ExportKindAnswer};
pub use readiness_bodies::{CheckAnswer, ReadinessBody, ReadinessRunAnswer, ReadinessRunsAnswer};
pub(crate) use said::cause_said;
pub(crate) use signed::signed_received;
pub use stored_run::StoredRun;
pub(crate) use utc::parse_utc;
pub use verify_bodies::{VerifyAnswer, VerifyBody};
pub use webhook_bodies::{DeliveryAnswer, WebhookAnswer, WebhookBody, WebhooksAnswer};
