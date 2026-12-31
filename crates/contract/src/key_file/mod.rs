//! A key file (ADR 0005 section 4: keys made on the developer's machine), its one reader and writer: an Ed25519 secret, its public
//! half, the origin and id the key was made with, and, for each wall the key is placed on, the ids its claims name there. A wall's
//! first agent is issued by the engine at the wall's founding, so a key's agent is known per wall, never before. The file is written
//! with mode 0600 and never printed; its secret is wiped when its one owner drops it. The file's text is parsed once, here, when it
//! is read, into typed fields (`KeyFile`); its text form (`KeyText`) is only what is read and written. The `jowgik` command and the
//! portal both read their key through this type, so no second parser of the file exists.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod halves;
pub mod held_key;
pub mod key_text;
mod making;
pub mod placed;
mod reading;
pub mod refusal;
mod showing;
mod storing;
pub mod writing;

pub use held_key::KeyFile;
pub use key_text::KeyText;
pub use placed::Placed;
pub use refusal::Refusal;
pub use writing::Writing;
