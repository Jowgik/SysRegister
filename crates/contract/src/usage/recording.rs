//! Appends one event to the ledger.

use crate::usage::entry::{Entry, source_of};
use crate::usage::ledger::Ledger;
use crate::usage::line::Line;
use crate::usage::source::Source;
use std::fs::OpenOptions;
use std::io::{Error, ErrorKind, Write};

impl Ledger {
    /// Appends `entry` from `source` at `at_micros` (microseconds since 1970-01-01T00:00:00Z) as one JSON line.
    ///
    /// # Errors
    /// `InvalidInput` when `entry` does not belong to `source`; the file's own error when the directory or segment
    /// cannot be opened or the line cannot be written.
    pub fn record(&self, at_micros: i64, source: &Source, entry: Entry) -> Result<(), Error> {
        if source_of(&entry) != *source {
            return Err(Error::new(ErrorKind::InvalidInput, "the entry belongs to another usage source"));
        }
        let mut bytes = serde_json::to_vec(&Line { at_micros, entry }).map_err(|err| Error::new(ErrorKind::InvalidData, err))?;
        bytes.push(b'\n');
        std::fs::create_dir_all(&self.dir)?;
        let mut file = OpenOptions::new().create(true).append(true).open(self.segment(source))?;
        file.write_all(&bytes)?;
        Ok(())
    }
}
