//! Request telemetry (defects 133, 141 and 142): the one owner of what the front saw of the requests it answered. Every request the
//! front answers makes one typed `Entry` at the one place a request is answered (`Front::respond`): its id, which the reply carries in
//! the `jowgik-request` header, its method and route, its status, how long the front took, the wall, agent and key its proof proved,
//! and the client its `user-agent` header names. Each proof a request presents is seen at the one proof door (`Front::entered`): proven,
//! with the use of its key's limit in the second, or refused, with its code.
//!
//! The per-wall request log is kept in the database (defects row 142; `store::request_log`): each proof that held gives the request one
//! line under the wall it proved, with the use of its key's limit, appended before the reply (`Front::logged_lines`, `Walls::log_request`)
//! and never changed or removed, outside the sealed record, row security holding it to its wall. A wall's read takes its latest
//! `TELEMETRY_LOG_ENTRIES` lines (`base::limits`, as the limits below) from there, under that wall's own setting (`Front::wall_log`), so a front started again reads them back. The counts (routes,
//! keys, refused proofs, clients) are the front process's, held in its memory since it started: they are no record, and a front started
//! again starts them empty, which every answer states by `since`. They are kept per wall a proof proved, or the wall a timed-out
//! request's path names when the front holds it, and once for the other requests no proof proved (an open route, a refused proof, a
//! request no route reads), which are counted there alone and whose latest
//! `TELEMETRY_LOG_ENTRIES` entries that memory keeps, never under another wall. A wall's read shows its own only, and the platform's read shows every wall's. A refused
//! proof is counted on a wall only when the front holds that wall, and by its code, never under the key or agent it names: a request that
//! proves nothing leaves no entry for an id it made up (`caller`).
//!
//! Connections the product's gate ended at a deadline are folded from the usage rows of the wall's environment (`Front::gate_timeouts`)
//! and counted as timeouts of the route their request head named, and of the route no route has when it named none (docs/defects.md row
//! 133).
//!
//! Memory is bounded: per wall and route, the latencies of the latest `TELEMETRY_LATENCIES` requests; per wall, at most
//! `TELEMETRY_CLIENTS` client names, the requests of any further name counted as beyond; the latest `TELEMETRY_LOG_ENTRIES` requests no
//! proof proved. A count past what a size holds is
//! held as beyond (`Count`), never at the largest number: the request is answered as it is, and the read that shows the count is refused.

mod answers;
pub mod client;
pub mod count;
mod count_shaping;
pub mod entry;
mod gate_timeouts;
mod held_wall;
pub mod kept;
pub mod key_count;
mod latency;
mod log_read;
mod logging;
pub mod proof;
mod reads;
mod recording;
mod request_shaping;
mod respond;
pub mod route_count;
pub mod seen;
mod seen_began;
mod seen_proofs;
mod stamp;
pub mod used;
pub mod wall_count;
mod wall_counting;
mod wall_shown;

pub use answers::{ClientAnswer, KeyTelemetryAnswer, RefusedProofAnswer, RequestAnswer, RouteTelemetryAnswer, StatusClassAnswer, TelemetryAnswer, WallTelemetryAnswer};
pub use client::Client;
pub use count::Count;
pub use entry::Entry;
pub use kept::Telemetry;
pub use key_count::KeyCount;
pub use proof::Proof;
pub use route_count::RouteCount;
pub use seen::Seen;
pub use stamp::REQUEST_HEADER;
pub use used::Used;
pub use wall_count::WallCount;
