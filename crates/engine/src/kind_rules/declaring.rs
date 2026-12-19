//! The project's declaring act as its wall sealed it, carried whole by a wall's move act (docs/design.md 4.7: "Each wall takes a
//! version by its own sealed move act, which holds the whole version, so each wall verifies alone"; founder, 2026-11-20, "build b").
//! A move that names a project proves, from what it carries and the sealer's public key alone, that the project's wall sealed an
//! act that declared the version: no other wall is read.
//!
//! What it holds, each as the project's wall sealed it and none re-copied into a list:
//! - the action of the declaring act (its fields and facts; its leaf is recomputed from them when it is read);
//! - the block of the project's wall that sealed the act (its fields; its head is recomputed from them);
//! - the inclusion proof of the action's leaf among the leaves the block wrote in the actions table;
//! - the sealer's signature over the block's wall, number and head.
//!
//! `proves` holds them together: the head is the head of the block's fields, it is signed by the sealer, and the action's leaf is a
//! leaf of the block. That the act declared this version, and for this project, is `Carried::traced`'s.

mod bytes;
mod proving;
pub mod whole;

/// The sealer's key a declaring act is proved against, named through the engine because `judge::carry` takes it: a caller of the
/// engine reaches the type through the crate whose function takes it (tests/compile-proof/src/closure.rs).
pub use ed25519_dalek::VerifyingKey;
pub use whole::Declaring;
