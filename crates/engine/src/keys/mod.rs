//! The key service (design.md section 8, "key service: wall keys, personal-value keys"; E4): where the wall keys live, outside
//! the record's database. The engine asks it for a wall's key when it opens the wall and never writes a key to any table; a
//! wall for which the service holds no key cannot be written, nor can its rows be read for use (the service's home is his to
//! set, founder-rulings.md#trigger-and-action, 2026-11-13: "for now, keep it here. I will create aws key or a separate db later"). The origins' keys are another matter: the record holds their public keys only (E1, `trigger::key`).
//!
//! A personal value's data key is drawn from the operating system's random bits at its first seal, kept wrapped under the wall's
//! wrapping key in that same separate database, and deleted by erasure; the value's row holds only its ciphertext and tag.
//!
//! `KeyStore` is the production service: the keys in a database of their own (ADR 0005, Asked 2). The service of the tests,
//! the map behind a lock (`empty`), keeps the keys in memory, lost at a restart; it exists only in a build with the `memory-keys` feature, which
//! only the test crates turn on, so a production build cannot name it.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod columns;
pub mod erasure;
pub mod erasure_act;
pub mod identity;
// The service of the tests stands only in a build with the feature, so a production build names neither it nor its imports.
#[cfg(feature = "memory-keys")]
pub mod in_memory;
pub mod key_store;
pub mod opened;
pub mod refusal;
pub mod sealed;
pub mod service;
mod steps;
pub mod value_keys;
pub mod wrap_key;

pub use columns::{DestroyedColumn, ValueKeyColumn, WallKeyColumn};
pub use erasure::Erasure;
pub use erasure::sensitive::SensitiveErasure;
pub use erasure_act::ErasureAct;
pub use identity::ValueId;
pub use identity::owner::Owner;
#[cfg(feature = "memory-keys")]
pub use in_memory::{MemoryKeys, empty};
pub use key_store::KeyStore;
pub use opened::Opened;
pub use sealed::Sealed;
pub use service::KeyService;
pub use value_keys::ValueKeys;
pub use wrap_key::WrapKey;
