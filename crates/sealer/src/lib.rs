//! The separate sealer (design.md E5 and section 8: "heads signed by a separate sealer and anchored outside"; design-gates.md
//! gate 1: "The seal's head is held where the engine cannot write, and the verifier checks against that head"; ADR 0002:
//! ed25519-dalek 2.1.1, RFC 8032). It reads the log the store writes (a wall's blocks as stored), signs each head with its own
//! key, and writes the signed head to a head store that is not the record's database.
//!
//! What keeps the engine out: the signing key and the write side of the head store are in this crate, and the engine crate
//! does not depend on it. The engine holds `ed25519_dalek::VerifyingKey` (the sealer's public key) and `seal::head::HeadSource` (the read
//! side), enough to check a signed head and nothing that makes or writes one. `tests/compile-proof/programs/engine` holds the
//! programs that prove no path of the engine reaches the key or the write.

pub mod held;
pub mod publish;
pub mod signing;
pub mod s3;
pub mod store;
