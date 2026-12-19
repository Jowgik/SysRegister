//! Signed heads (design.md E5: "heads signed by a separate sealer and anchored outside"; design-gates.md gate 1: "The seal's
//! head is held where the engine cannot write, and the verifier checks against that head"; RFC 8032, Ed25519). The head of a
//! block is signed by the sealer, whose key the engine process is never given, and the signed head is written to a head
//! store the engine cannot write. This module holds what the engine and the verifier may hold: the unsigned claim (`Head`),
//! the signed head (`SignedHead`), the sealer's public key (`SealerKey`) and the read side of a head store (`HeadSource`).
//! The signing key and the write side are in the `sealer` crate, which the engine crate does not depend on.
//!
//! A head is checked against the sealer's key (`SignedHead::published`), and only a head that passes becomes a
//! `Published`, the value the verifier compares a chain with. A head that does not pass is refused, never read as "nothing
//! was published".

pub mod anchored;
pub mod key;
pub mod placed;
mod proven;
pub mod settled;
pub mod signed;
pub mod source;
pub mod standing;
pub mod unsigned;

pub use anchored::Anchored;
pub use key::sealer_key;
pub use placed::{Latest, Placed};
pub use settled::Stands;
pub use signed::SignedHead;
pub use source::HeadSource;
pub use standing::Standing;
pub use unsigned::Head;
