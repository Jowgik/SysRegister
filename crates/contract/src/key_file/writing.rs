//! Is how a key file is written.

use std::fs::OpenOptions;

/// The mode a key file is written with on Unix: read and written by its owner only. Elsewhere the file takes its folder's access.
#[cfg(unix)]
const OWNER_ONLY: u32 = 0o600;

/// How a key file is written: made new (never over another file), or written again in place.
#[derive(Debug, Clone)]
pub enum Writing {
    /// A new file; an existing one is refused.
    New,
    /// The file the key was read from, written again.
    Again,
}

impl Writing {
    /// How the file is opened: a new one is made and never opened over another, one written again is cut to nothing first.
    pub(super) fn options(self) -> OpenOptions {
        let mut options = OpenOptions::new();
        let _how = match self {
            Self::New => options.write(true).create_new(true),
            Self::Again => options.write(true).truncate(true),
        };
        #[cfg(unix)]
        let _owner_only = std::os::unix::fs::OpenOptionsExt::mode(&mut options, OWNER_ONLY);
        options
    }
}
