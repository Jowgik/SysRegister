//! `jowgik verify` (docs/defects.md V1): the checks a customer runs on their own machine, with no call to the front, over files they
//! were given and the sealer's public key. Each check is the engine's own, run as the server runs it, never a second copy:
//!
//! - `verify head`: a signed head (`GET /v1/walls/{wall}/heads/{number}`, `contract::anchored::HeadAnswer`) held to the sealer's key by
//!   `seal::head::SignedHead::published`, the check a writer resumes against.
//! - `verify chain`: a wall's chain of blocks from its exported history walked against that signed head by `seal::verify::Chain::intact`,
//!   the one walk `verify_chain` makes; a chain that does not hold is the engine's `ChainNotIntact` (JG720) with the seal's report
//!   whole, its findings ordered by commit, so the first failing block is the first finding.
//! - `verify declaring`: a kind's declaring act (`GET /v1/walls/{wall}/kinds/{kind}/declaring`) proved by
//!   `engine::kind_rules::declaring::Declaring::proves` (the block's head is the head of its fields, the sealer signed it, the action's
//!   leaf is in its actions table), then read back by `Carried::stored`, the engine's one reader of a sealed act's carried version.
//!
//! The sealer's key file is its 32 bytes, as the head store's reader takes it (`HEAD_STORE_SEALER_KEY_FILE`). Every refusal is the
//! engine's or the seal's own, with its code; a file that cannot be read is `VerifyFileUnread`.

mod chain_check;
mod declaring_check;
mod files;
mod head_check;
mod refused;
mod shown_head;

pub use chain_check::chain;
pub use declaring_check::declaring;
pub use files::{published, sealer};
pub use head_check::head;
