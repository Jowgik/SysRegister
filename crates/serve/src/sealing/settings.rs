//! The sealer's settings.

use super::Own;
use super::halted::Halted;
use super::source::Source;
use crate::Setting;
use std::time::Duration;

/// The sealer's settings: the two record databases and the wall keys' database, as the front reads them, where the sealer's seed is read
/// and the wait between passes.
#[derive(Debug, Clone)]
pub struct Settings {
    pub(super) sandbox: String,
    pub(super) live: String,
    pub(super) keys: String,
    pub(super) seed: Source,
    pub(super) interval: Duration,
}

impl Settings {
    /// The settings from the process's environment: `SREG_SANDBOX_URL`, `SREG_LIVE_URL`, `SREG_KEYS_URL`,
    /// `HEAD_STORE_SEALER_SEED_FILE` and `SREG_SEALER_INTERVAL_MS`; the head store's own settings (`HEAD_STORE_BUCKET`,
    /// `HEAD_STORE_RETENTION_DAYS`, `HEAD_STORE_CA_FILE` and the credential file `HEAD_STORE_CREDENTIAL_FILE`) are read when it
    /// connects.
    ///
    /// # Errors
    /// `Halted::Shared` or `Halted::Unset` naming the setting that is not set; `IntervalNotANumber`.
    pub fn from_environment() -> Result<Self, Halted> {
        let milliseconds: u64 = Own::Interval.read()?.to_string_lossy().parse().map_err(Halted::IntervalNotANumber)?;
        Ok(Self {
            sandbox: Setting::Sandbox.read().map_err(Halted::Shared)?,
            live: Setting::Live.read().map_err(Halted::Shared)?,
            keys: Setting::Keys.read().map_err(Halted::Shared)?,
            seed: Source::named(Own::Seed.read()?),
            interval: Duration::from_millis(milliseconds),
        })
    }
}
