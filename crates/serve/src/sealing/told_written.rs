//! The writing of a line to the host.

use super::halted::Halted;
use super::told::Told;
use std::io::Write as _;

impl Told {
    /// The line written on the standard output, with its end of line.
    ///
    /// # Errors
    /// `Told` with the write's own failure: the host no longer reads what the sealer tells it.
    pub(super) fn written(&self) -> Result<(), Halted> {
        let mut out = std::io::stdout().lock();
        writeln!(out, "{}", self.line()).map_err(Halted::Told)?;
        out.flush().map_err(Halted::Told)
    }
}
