//! The sealing run: the sealer (design.md E5, section 8; ADR 0004) as a process. Its binary, `sreg-sealer`, is a process of its own with
//! its own key, never the front's: it reads each wall's committed blocks from the record (`Walls::stored_chains`, which starts no
//! writer and writes nothing), signs each head it has not signed with the sealer's key (`HostSealer::seal_log`), and writes it to the head
//! store the front reads (`S3Heads`). It runs until it is stopped, one pass after another. It asks that store for a wall's latest head once
//! and holds it (`HeldHeads`): a pass over a wall with no new block makes no request to the store. Beside the blocks it signs each wall's
//! log of the units its refused moves name (`pass_refusals`; `seal::refusal_log`), into the same store under the log's own id. The host is
//! told of the walls' heads alone.
//!
//! It lives in the front's package, not in `crates/sealer`, because the record is read only through the engine (founder-rulings.md,
//! "no direct row. put all through engine") and `crates/sealer` is a level below the engine (tests/layers); the key and the signing stay in
//! `crates/sealer`, and the front's own binary never calls this module.

pub mod came;
pub mod halted;
mod own_read;
mod pass;
mod run;
pub mod sealed;
mod sealer_of;
mod seed;
pub mod settings;
pub mod source;
pub mod taken;
mod tell;
pub mod told;
mod told_written;
pub mod untold;

pub use came::Came;
pub use halted::Halted;
pub use pass::{pass, pass_refusals};
pub use run::{SEALER_KEYS_POOL, SEALER_LIVE_POOL, SEALER_SANDBOX_POOL, run};
pub use sealed::Sealed;
pub use sealer_of::sealer_of;
pub use settings::Settings;
pub use source::{INPUT, Source};
pub use taken::{Taking, drained};
pub use told::Told;
pub use untold::Untold;

/// A setting of the sealer's own, which the front does not read. `Debug` shows its variable's name, so the message of a stop names
/// what to set.
#[derive(Clone, PartialEq, Eq)]
pub enum Own {
    /// `HEAD_STORE_SEALER_SEED_FILE`: where the sealer's 32-byte Ed25519 seed (RFC 8032) is read, which no other process reads: a file's
    /// path, or `INPUT` for the standard input (`Source`).
    Seed,
    /// `SREG_SEALER_INTERVAL_MS`: the milliseconds the sealer waits between one pass and the next.
    Interval,
}

impl Own {
    /// The variable's name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Seed => "HEAD_STORE_SEALER_SEED_FILE",
            Self::Interval => "SREG_SEALER_INTERVAL_MS",
        }
    }
}

impl std::fmt::Debug for Own {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
