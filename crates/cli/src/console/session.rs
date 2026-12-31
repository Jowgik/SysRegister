//! The console's session on this machine: one file in this user's config folder, which that user alone can read. It names the console the
//! session is of, so the session is sent to no other.

use crate::Failure;
use crate::console::route::Route;
use crate::credential::{Unread, Unwritten};
use crate::http::unanswered::Served;
use crate::http::{Address, Asked, Reply};
use base::id;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{DirBuilder, OpenOptions};
use std::io::{Error, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use zeroize::{Zeroize as _, Zeroizing};

/// The variable that names this user's folder.
#[cfg(windows)]
const HOME: &str = "APPDATA";
/// The variable that names this user's folder.
#[cfg(not(windows))]
const HOME: &str = "HOME";

/// The command's folder in this user's folder. On Windows the folder is under the user's application data, whose access is that user's.
#[cfg(windows)]
const FOLDER: &str = "sreg";
/// The command's folder in this user's folder.
#[cfg(not(windows))]
const FOLDER: &str = ".config/sreg";

/// The session's file in the command's folder.
const FILE: &str = "session.json";

/// The modes a folder and a file are made with on Unix: their owner's alone.
#[cfg(unix)]
const FOLDER_MODE: u32 = 0o700;
#[cfg(unix)]
const FILE_MODE: u32 = 0o600;

/// A session of a console. Its `Debug` names no token: its token signs in whoever holds it.
pub struct Session {
    console: Address,
    token: Zeroizing<String>,
}

/// A session as its file holds it, its token wiped on drop.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionText {
    console: String,
    token: String,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session")
    }
}

impl std::fmt::Debug for SessionText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SessionText")
    }
}

impl Drop for SessionText {
    fn drop(&mut self) {
        self.token.zeroize();
    }
}

/// The command's folder.
fn folder() -> Result<PathBuf, Failure> {
    match std::env::var_os(HOME) {
        Some(home) if !home.is_empty() => Ok(PathBuf::from(home).join(FOLDER)),
        Some(_) | None => Err(Failure::KeyFileUnread(Unread::NoFolder(HOME))),
    }
}

/// `text` in the file `at`, new and its owner's alone.
fn written(at: &Path, text: &str) -> Result<(), Error> {
    let mut options = OpenOptions::new();
    let _new = options.write(true).create_new(true);
    #[cfg(unix)]
    let _owners = std::os::unix::fs::OpenOptionsExt::mode(&mut options, FILE_MODE);
    let mut file = options.open(at)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// `text` kept as `file` in `folder`, whole or not at all: written beside it, then given its name.
fn kept(folder: &Path, text: &str) -> Result<(), Error> {
    let mut maker = DirBuilder::new();
    let _parents = maker.recursive(true);
    #[cfg(unix)]
    let _owners = std::os::unix::fs::DirBuilderExt::mode(&mut maker, FOLDER_MODE);
    maker.create(folder)?;
    let fresh = folder.join(format!("{FILE}.{}", id::issue()));
    let named = written(&fresh, text).and_then(|()| std::fs::rename(&fresh, folder.join(FILE)));
    if named.is_err() {
        // The write's own failure is the one told; a part-written file holds a session, so it is taken away.
        let _removed = std::fs::remove_file(&fresh);
    }
    named
}

impl Session {
    /// The session `token` of `console`, when the token is one a header can carry.
    pub(super) fn of(console: Address, token: Zeroizing<String>) -> Option<Self> {
        let carried = !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic());
        carried.then_some(Self { console, token })
    }

    /// This user's session.
    ///
    /// # Errors
    /// `KeyFileUnread`: `NotSignedIn` when there is none, or why its file is not one to use.
    pub(super) fn read() -> Result<Self, Failure> {
        let text = Zeroizing::new(std::fs::read_to_string(folder()?.join(FILE)).map_err(|unread| {
            let why = unread.kind();
            Failure::KeyFileUnread(if why == ErrorKind::NotFound { Unread::NotSignedIn } else { Unread::Session(why) })
        })?);
        let mut held: SessionText = serde_json::from_str(&text).map_err(|not_a_session| Failure::KeyFileUnread(Unread::NotASession(not_a_session.classify())))?;
        let console = Address::parse(&held.console, Served::Console).map_err(|_no_console| Failure::KeyFileUnread(Unread::SessionMalformed))?;
        Self::of(console, Zeroizing::new(std::mem::take(&mut held.token))).ok_or(Failure::KeyFileUnread(Unread::SessionMalformed))
    }

    /// The session kept as this user's, in place of one kept before.
    ///
    /// # Errors
    /// `KeyFileUnread` (`NoFolder`) when this user's folder is not known; `KeyFileUnwritten` when the file cannot be written.
    pub(super) fn keep(&self) -> Result<(), Failure> {
        let held = SessionText { console: self.console.to_string(), token: self.token.as_str().to_owned() };
        let text = Zeroizing::new(serde_json::to_string(&held).map_err(|unmade| Failure::KeyFileUnwritten(Unwritten::Session(Error::from(unmade).kind())))?);
        kept(&folder()?, &text).map_err(|unkept| Failure::KeyFileUnwritten(Unwritten::Session(unkept.kind())))
    }

    /// The session taken off this machine.
    ///
    /// # Errors
    /// `KeyFileUnwritten` when its file cannot be removed.
    pub(super) fn forget() -> Result<(), Failure> {
        std::fs::remove_file(folder()?.join(FILE)).map_err(|unremoved| Failure::KeyFileUnwritten(Unwritten::Session(unremoved.kind())))
    }

    /// The console the session is of.
    pub(super) const fn console(&self) -> &Address {
        &self.console
    }

    /// `route` asked of the console by this session.
    ///
    /// # Errors
    /// As `Address::exchanged`.
    pub(super) fn asked(&self, route: &Route, body: Option<&Value>) -> Result<Reply, Failure> {
        let bearer = Zeroizing::new(["Bearer ", self.token.as_str()].concat());
        self.console.exchanged(Served::Console, &Asked { method: route.method(), path: &route.path(), headers: &[("authorization", bearer.as_str())], body })
    }
}
