//! The front's settings loaded from the process's environment.

use crate::setting::Setting;
use crate::settings::Settings;
use crate::stopped::Stopped;
use std::path::PathBuf;

impl Setting {
    /// The setting's value.
    pub(crate) fn read(&self) -> Result<String, Stopped> {
        std::env::var(self.name()).map_err(|why| Stopped::Unset(self.clone(), why))
    }
}

impl Settings {
    /// The settings from the process's environment: `SREG_FRONT_ADDRESS`, `SREG_SANDBOX_URL`, `SREG_LIVE_URL`,
    /// `SREG_PORTAL_KEY`, `SREG_KEYS_URL`.
    ///
    /// # Errors
    /// `Stopped::Unset` naming the setting that is not set.
    pub fn from_environment() -> Result<Self, Stopped> {
        let limit = match std::env::var(Setting::Limit.name()) {
            Ok(text) => Some(text.parse::<u64>().map_err(|_unparsed| Stopped::LimitInvalid)?),
            Err(std::env::VarError::NotPresent) => None,
            Err(why) => return Err(Stopped::Unset(Setting::Limit, why)),
        };
        let product_dir = match std::env::var(Setting::ProductDir.name()) {
            Ok(text) => Some(PathBuf::from(text)),
            Err(std::env::VarError::NotPresent) => None,
            Err(why) => return Err(Stopped::Unset(Setting::ProductDir, why)),
        };
        Ok(Self { address: Setting::Address.read()?, sandbox: Setting::Sandbox.read()?, live: Setting::Live.read()?, portal: Setting::Portal.read()?, keys: Setting::Keys.read()?, limit, product_dir })
    }
}
