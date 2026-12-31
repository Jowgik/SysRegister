//! What a flag that may be left out chooses: each a sealed case of its own, so leaving a flag out is a choice the usage names and never
//! an absence met later.

use crate::Failure;
use crate::credential::Unread;
use crate::http::{Address, Front};
use crate::http::unanswered::Served;
use serve::keys::Secret;
use std::path::Path;
use zeroize::Zeroizing;

/// The variable a developer's program holds its secret key in, as both SDKs name it.
pub(super) const SECRET_VARIABLE: &str = "SREG_SECRET_KEY";
/// The variable a developer's program holds its product's address in, as the MCP names it.
pub(super) const FRONT_VARIABLE: &str = "SREG_URL";
/// The console Jowgik runs.
pub(super) const CONSOLE: &str = "https://console.sysregister.com";

/// The value of `variable`; one not set, or not text, leaves the command without what it needs.
fn variable(name: &str) -> Result<String, Failure> {
    std::env::var(name).map_err(|_unset_or_not_text| Failure::Usage)
}

/// Where the secret key a deploy signs with is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretFrom {
    /// From this file, which holds its text alone.
    File(String),
    /// From `SREG_SECRET_KEY`.
    Variable,
}

impl SecretFrom {
    /// The secret key.
    ///
    /// # Errors
    /// `KeyFileUnread` for a file that cannot be read; `Usage` when the variable is not set; the front's `SecretUnread` (JG1560) for a
    /// text that is no secret key.
    pub(crate) fn secret(&self) -> Result<Secret, Failure> {
        let text = Zeroizing::new(match self {
            Self::File(path) => std::fs::read_to_string(Path::new(path)).map_err(|unread| Failure::KeyFileUnread(Unread::Secret(unread.kind())))?,
            Self::Variable => variable(SECRET_VARIABLE)?,
        });
        Secret::parse(text.trim()).map_err(Failure::refused)
    }
}

/// Which front a deploy is driven against.
#[derive(Debug, Clone)]
pub enum FrontNamed {
    /// The one named.
    At(Front),
    /// The one `SREG_URL` names.
    Variable,
}

impl FrontNamed {
    /// The front.
    ///
    /// # Errors
    /// `Usage` when the variable is not set; as `Front::at`.
    pub(crate) fn front(self) -> Result<Front, Failure> {
        match self {
            Self::At(front) => Ok(front),
            Self::Variable => Front::at(&variable(FRONT_VARIABLE)?),
        }
    }
}

/// Which console a person signs in to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsoleNamed {
    /// The one at this address.
    At(Address),
    /// The one Jowgik runs.
    Jowgiks,
}

impl ConsoleNamed {
    /// The console's address.
    ///
    /// # Errors
    /// As `Address::parse`.
    pub(crate) fn address(self) -> Result<Address, Failure> {
        match self {
            Self::At(address) => Ok(address),
            Self::Jowgiks => Address::parse(CONSOLE, Served::Console),
        }
    }
}

/// A text the console takes or leaves out, as its form does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stated {
    /// This text.
    Text(String),
    /// None: the order names none.
    Unstated,
}
