//! What the engine holds of a unit's last version.

use super::version::Version;

/// What the engine holds of a unit's last version: none yet, or the version held to its chain. Absence is a case, not a
/// version 0. A version read back (`VersionRow::stored`) is no last version until `VersionRow::held` holds it to its chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Last {
    /// The unit has no version: the next is version 1.
    Never,
    /// The unit's last version, made by `VersionRow::following` or held to its chain by `VersionRow::held`.
    Was(Version),
}
