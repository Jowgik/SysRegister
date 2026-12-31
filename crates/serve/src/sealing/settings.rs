//! The sealer's settings.

use super::Own;
use super::halted::Halted;
use super::source::Source;
use crate::Setting;
use std::time::Duration;
use zeroize::Zeroizing;

/// The sealer's settings: the two record databases and the wall keys' database, as the front reads them, where the sealer's seed is read
/// and the wait between passes. Each database's URL holds a password, so it is in no `Debug` and is wiped when it is dropped.
#[derive(Clone)]
pub struct Settings {
    pub(super) sandbox: Zeroizing<String>,
    pub(super) live: Zeroizing<String>,
    pub(super) keys: Zeroizing<String>,
    pub(super) seed: Source,
    pub(super) interval: Duration,
}

impl std::fmt::Debug for Settings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Settings").field("seed", &self.seed).field("interval", &self.interval).finish_non_exhaustive()
    }
}

impl Settings {
    /// The settings from the process's environment: `SREG_SANDBOX_URL`, `SREG_LIVE_URL`, `SREG_KEYS_URL`,
    /// `HEAD_STORE_SEALER_SEED_FILE` and `SREG_SEALER_INTERVAL_MS`; the head store's own settings (`HEAD_STORE_BUCKET`,
    /// `HEAD_STORE_RETENTION_DAYS`, `HEAD_STORE_CA_FILE` and the credential file `HEAD_STORE_CREDENTIAL_FILE`) are read when it
    /// connects.
    ///
    /// # Errors
    /// `Halted::Shared`, `Halted::Unset`, `Halted::Empty` or `Halted::NotANumber` naming the setting.
    pub fn from_environment() -> Result<Self, Halted> {
        let milliseconds: u64 = Own::Interval.read()?.to_string_lossy().parse().map_err(|why| Halted::NotANumber(Own::Interval, why))?;
        Ok(Self {
            sandbox: Zeroizing::new(Setting::Sandbox.read().map_err(Halted::Shared)?),
            live: Zeroizing::new(Setting::Live.read().map_err(Halted::Shared)?),
            keys: Zeroizing::new(Setting::Keys.read().map_err(Halted::Shared)?),
            seed: Source::named(Own::Seed.read()?),
            interval: Duration::from_millis(milliseconds),
        })
    }
}

#[cfg(test)]
#[path = "../../tests/doors/database_url.rs"]
mod doors;
