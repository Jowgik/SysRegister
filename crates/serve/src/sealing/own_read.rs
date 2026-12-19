//! The reading of a setting of the sealer's own.

use super::Own;
use super::halted::Halted;

impl Own {
    pub(super) fn read(&self) -> Result<std::ffi::OsString, Halted> {
        std::env::var_os(self.name()).ok_or(Halted::Unset(self.clone()))
    }
}
