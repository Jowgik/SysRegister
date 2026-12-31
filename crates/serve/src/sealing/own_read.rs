//! The reading of a setting of the sealer's own.

use super::Own;
use super::halted::Halted;

impl Own {
    pub(super) fn read(&self) -> Result<std::ffi::OsString, Halted> {
        match crate::environment::variable(self.name()) {
            Some(value) if value.is_empty() => Err(Halted::Empty(self.clone())),
            Some(value) => Ok(value),
            None => Err(Halted::Unset(self.clone())),
        }
    }
}
