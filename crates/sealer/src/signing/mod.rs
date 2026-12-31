//! The sealer (design.md E5): holds the signing key, reads a wall's stored blocks, and signs each head it has not signed.
//! The key is made from a seed the sealer's own host gives it; no engine type holds it or can be handed it. The sealer signs
//! only a log that holds together against the head it signed last: a log that was changed, cut or rolled back is not signed,
//! the report that says why is returned, and the head store is left as it was.

pub mod outcome;
mod seal_log;
pub mod signer;

pub use outcome::Outcome;
pub use seal_log::seal_log;
pub use ed25519_dalek::SigningKey;
pub use signer::{key_of_seed, sign, Sealer};
