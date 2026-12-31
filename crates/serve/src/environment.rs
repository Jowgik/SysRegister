//! The front's and the sealer's settings read from the process's environment: the one place this crate reads it.

use crate::request_limit::{RequestLimit, RequestLimits};
use crate::setting::Setting;
use crate::settings::Settings;
use crate::stopped::Stopped;
use base::id;
use contract::refusal::Refusal;
use std::env::VarError;
use std::ffi::OsString;
use std::num::{NonZeroU32, ParseIntError};
use std::path::PathBuf;
use std::str::FromStr;
use trigger::key::PublicKey;
use zeroize::Zeroizing;

impl Setting {
    /// The setting's value.
    pub(crate) fn read(&self) -> Result<String, Stopped> {
        self.filled(std::env::var(self.name()).map_err(|why| Stopped::Unset(self.clone(), why))?)
    }

    /// The value of a setting that may be absent (`Setting::Limit`, `Setting::ProductDir`, `Setting::SandboxRequests`,
    /// `Setting::LiveRequests`), when it is set.
    fn read_when_set(&self) -> Result<Option<String>, Stopped> {
        match std::env::var(self.name()) {
            Ok(value) => self.filled(value).map(Some),
            Err(VarError::NotPresent) => Ok(None),
            Err(why @ VarError::NotUnicode(_)) => Err(Stopped::Unset(self.clone(), why)),
        }
    }

    fn filled(&self, value: String) -> Result<String, Stopped> {
        if value.is_empty() { Err(Stopped::Empty(self.clone())) } else { Ok(value) }
    }

    fn number<T: FromStr<Err = ParseIntError>>(&self, text: &str) -> Result<T, Stopped> {
        text.parse().map_err(|why| Stopped::NotANumber(self.clone(), why))
    }

    /// The limit of requests a second the setting states: `Unlimited` when it is not set, by the founder's ruling ("no number. a dev can
    /// setup if needed. but we don't give."), and a refusal for any value that is no whole number of one or more.
    fn request_limit(&self) -> Result<RequestLimit, Stopped> {
        match self.read_when_set()? {
            Some(text) => text.parse().map(RequestLimit::ASecond).map_err(|why| Stopped::NotARequestLimit(self.clone(), why)),
            None => Ok(RequestLimit::Unlimited),
        }
    }

    /// The setting's value, base64 of a public key's 32 bytes, kept as text once it reads as a key: the platform wall names the key's
    /// origin, id and agent, so the ones given here are let go.
    fn public_key(&self) -> Result<String, Stopped> {
        let text = self.read()?;
        let bytes = contract::wire::bytes(&text).map_err(|refusal| Stopped::NotAKey(self.clone(), refusal))?;
        let _key = PublicKey::parse(|_named| id::issue(), &bytes).map_err(|refusal| Stopped::NotAKey(self.clone(), Refusal::Trigger(refusal)))?;
        Ok(text)
    }
}

/// The environment's value of the setting named `name`, text or not, or none when it is not set: what the sealer's own settings are
/// read by.
pub(crate) fn variable(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

impl Settings {
    /// The settings from the process's environment: `SREG_FRONT_ADDRESS`, `SREG_SANDBOX_URL`, `SREG_LIVE_URL`,
    /// `SREG_PORTAL_KEY`, `SREG_KEYS_URL`, `SREG_LIVE_POOL`, and `SREG_DATABASE_LIMIT`, `SREG_PRODUCT_DIR`,
    /// `SREG_SANDBOX_REQUESTS_A_SECOND` and `SREG_LIVE_REQUESTS_A_SECOND` when they are set.
    ///
    /// # Errors
    /// `Stopped::Unset`, `Stopped::Empty`, `Stopped::NotANumber`, `Stopped::NotARequestLimit` or `Stopped::NotAKey` naming the setting.
    pub fn from_environment() -> Result<Self, Stopped> {
        let limit = match Setting::Limit.read_when_set()? {
            Some(text) => Some(Setting::Limit.number(&text)?),
            None => None,
        };
        let requests = RequestLimits::new(Setting::SandboxRequests.request_limit()?, Setting::LiveRequests.request_limit()?);
        let live_pool: NonZeroU32 = Setting::LivePool.number(&Setting::LivePool.read()?)?;
        Ok(Self {
            address: Setting::Address.read()?,
            sandbox: Zeroizing::new(Setting::Sandbox.read()?),
            live: Zeroizing::new(Setting::Live.read()?),
            portal: Setting::Portal.public_key()?,
            keys: Zeroizing::new(Setting::Keys.read()?),
            limit,
            product_dir: Setting::ProductDir.read_when_set()?.map(PathBuf::from),
            live_pool: live_pool.get(),
            requests,
        })
    }
}
