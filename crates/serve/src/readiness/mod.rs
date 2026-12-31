//! The readiness run's measurement (ADR 0005 section 7; design.md section 8: "A readiness run measures a product's latest kinds in
//! its sandbox. Live keys do not wait on it; a failed run warns the developer heavily"): the six checks of one run on a sandbox wall,
//! each measured by the engine from the wall's sealed record or through the engine's own path, never reported by the developer. The
//! routes, their bodies and the runs' service file are `ops`'s; what each check measures is this module's alone.
//!
//! Check 4, a command sent twice is answered once (design.md section 11: "callers retry by key"), is measured by sending: the latest
//! act of the record whose trigger an origin signed is sent to the wall's writer twice, as stored, by its own trigger id and custom
//! key. The writer answers a used trigger from its memory with the outcome its record holds and writes nothing
//! (`engine::acts::Used::standing`), so the check passes when both answers are that act's recorded outcome and the record read after
//! holds one act and no repeat for the trigger. The engine holds no developer's private key, so the command sent is the product's
//! own, signed by its origin; the run adds no row to the record.

pub mod answers;
mod building;
pub mod carried_build;
pub mod checked;
mod measured;
pub mod realized;
pub mod resent;
mod suite;
mod twice;
pub mod used;

pub use answers::Answers;
pub use carried_build::CarriedBuild;
pub use realized::Realized;
pub use resent::Resent;
pub use used::Used;
