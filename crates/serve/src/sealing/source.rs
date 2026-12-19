//! Where the sealer's seed is read from.

/// The value of `HEAD_STORE_SEALER_SEED_FILE` that names the standard input, so a process that starts the sealer hands it the seed and no
/// file holds it.
pub const INPUT: &str = "-";

/// Where the sealer's seed is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A file of 32 bytes.
    File(std::path::PathBuf),
    /// The standard input: 32 bytes, then its end.
    Input,
}

impl Source {
    /// The source the setting's value names.
    pub(super) fn named(value: std::ffi::OsString) -> Self {
        if value == INPUT { Self::Input } else { Self::File(std::path::PathBuf::from(value)) }
    }
}
