//! Where a trigger comes from (variant B of lane trigger-b, 2026-11-17; founder: "not sure. ab test" on the timed trigger): a
//! trigger is either signed by an origin's key (`Signed`, the proof of E1) or caused by one of its own kind with no key at all
//! (`Caused`): the writer starts the act itself, from the wall's clock or because another act applied, and the trigger records
//! the kind and the version of the kind that caused it, and by what (`By`): a due time, a due time on a node, an act, or an act on a unit. The source is one of the two,
//! never both and never neither: a stored trigger holds the proof or the cause, and its table checks it.

pub mod behind;
pub mod by;
pub mod caused;
mod caused_bytes;
pub mod origin;
mod source_fields;
pub mod vouch;

pub use behind::Behind;
pub use by::By;
pub use caused::Caused;
pub use origin::{Source, SourceCase};
pub use vouch::Vouch;
