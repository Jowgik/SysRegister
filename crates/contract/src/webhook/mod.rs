//! The retired webhook file's line (ADR 0014; ADR 0005, section 4, "The four product keys of design.md:138"): what
//! `<SREG_PRODUCT_DIR>/service/webhooks.jsonl` held, an endpoint the front registered for a wall or the outcome of one delivery to it,
//! one JSON object a line. The store is now two tables in the wall's environment database (`serve::webhooks`; founder, 2026-12-17:
//! "we should not use file."), and this line is read by the operator's one-time import alone (`serve::webhooks::import`); no route and
//! no loop reads or writes the file. A line names ids, a URL, a time, an outcome, a status and a count only: no fact value (ADR 0014,
//! Privacy).
//!
//! Every id is a version-7 id (`base::id::parse`) and the outcome a closed set, so a line that holds another id or another word is
//! refused when it is read, never passed on as text.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod address;
mod address_parsing;
pub mod address_refused;
pub mod delivered;
mod public;
pub mod store_file;
pub mod webhook_line;

pub use address::{Address, Host};
pub use address_refused::AddressRefused;
pub use delivered::Delivered;
pub use store_file::{FILE, SERVICE, file};
pub use webhook_line::WebhookLine;
