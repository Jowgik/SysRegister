//! The proof of origin (ADR 0002, rule 1: "every trigger carries proof of its origin"). A `Claim` is what a trigger says;
//! its origin signs it into a `Received`; the engine proves a `Received` against the origin's keys at the writer's time
//! and gets a `Trigger`, the only way to one, which takes that time as its own. The proof is an Ed25519 signature
//! (RFC 8032) by the origin's private key over the leaf of a fixed list of every field of the claim, so the encoding is the
//! one formula of `base::leaf`, unambiguous by its construction, and no field can move into another; the engine proves it
//! with the origin's public key valid at the time (design.md E1). The check is a pure function: the claim, the keys and a time
//! in, a trigger or a refusal out.

pub mod checked;
mod claim_fields;
pub mod custom;
mod custom_bytes;
pub mod message;
pub mod named;
pub mod operation_key;
pub mod proof;
pub mod received;
mod received_bytes;
pub mod said;
mod sign;
pub mod signature;
pub mod signer;
pub mod verify;

pub use checked::Checked;
pub use custom::{CUSTOM_LONGEST, Custom, CustomCase};
pub use named::Named;
pub use operation_key::OperationKey;
pub use proof::Proof;
pub use received::Received;
pub use said::Claim;
pub use signature::Signature;
pub use signer::Signer;
