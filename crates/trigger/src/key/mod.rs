//! An origin's keys (design.md E1, RFC 8032): the origin signs its trigger with its private key and the engine proves it with
//! the origin's public key that is valid at the act's time. The private key stays with the origin: `OriginKey` is its side, with
//! no getter for the secret, a `Debug` that prints it redacted, and nothing that writes it; the store and the engine hold
//! public keys only. A public key is stored as a key row (the wall, the origin, the key's id, the public key and the time it
//! starts) that is never updated or deleted, and ends by a later row that names it with its end time (`KeyEndRow`); the keys
//! valid at a time are folded from those rows (`fold`). A key is one key by its id: it compares and orders by its id alone, so
//! a set of keys holds each key under the id the key holds, never under an id a caller pairs with it.

pub mod held_key;
pub mod key_end;
pub mod key_end_row;
pub mod key_meta;
mod key_meta_bytes;
pub mod key_named;
pub mod key_row;
mod predefined;
pub mod role;
pub mod tag;
pub mod key_set;
mod length;
pub mod origin_key;
pub mod public_key;
mod public_key_bytes;
pub mod validity;

pub use held_key::HeldKey;
pub use key_end::KeyEnd;
pub use key_end_row::KeyEndRow;
pub use key_meta::KeyMeta;
pub use key_named::KeyNamed;
pub use key_row::KeyRow;
pub use role::Role;
pub use tag::Tag;
pub use key_set::KeySet;
pub use origin_key::OriginKey;
pub use public_key::PublicKey;
pub use validity::Validity;
