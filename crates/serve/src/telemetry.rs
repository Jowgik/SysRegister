//! Request telemetry (defects 133, 141 and 142): the one owner of what the front saw of the requests it answered. Every request the
//! front answers makes one typed `Entry` at the one place a request is answered (`Front::respond`): its id, which the reply carries in
//! the `jowgik-request` header, its method and route, its status, how long the front took, the wall, agent and key its proof proved,
//! and the client its `user-agent` header names. Each proof a request presents is seen at the one proof door (`Front::entered`): proven,
//! with the use of its key's limit in the second, or refused, with its code.
//!
//! The telemetry is the front process's, held in its memory since it started, never written to a wall or the store: it is no record,
//! and a front started again starts it empty, which every answer states by `since`. It is kept per wall a proof proved, and once for
//! the requests no proof proved (an open route, a refused proof, a request no route reads): a wall's read shows its own entries only,
//! and the platform's read shows every wall's. A refused proof is counted on a wall only when the front holds that wall, and by its code,
//! never under the key or agent it names: a request that proves nothing leaves no entry for an id it made up (`caller`).
//!
//! Memory is bounded: per wall and route, the latencies of the latest `WINDOW` requests; per wall, the latest `LOG` entries and at most
//! `CLIENTS` client names, the requests of any further name counted as beyond. Counters saturate at `usize::MAX`, which no front reaches.

mod answers;
pub mod client;
pub mod entry;
mod held_wall;
pub mod kept;
pub mod key_count;
mod latency;
pub mod proof;
mod reads;
mod recording;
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
pub use entry::Entry;
pub use kept::Telemetry;
pub use key_count::KeyCount;
pub use proof::Proof;
pub use route_count::RouteCount;
pub use seen::Seen;
pub use stamp::REQUEST_HEADER;
pub use used::Used;
pub use wall_count::WallCount;
