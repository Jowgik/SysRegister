//! Reads the lines of a segment.

use crate::usage::entry::source_of;
use crate::usage::ledger::Ledger;
use crate::usage::line::Line;
use crate::usage::source::Source;
use std::io::{Error, ErrorKind};
use std::path::Path;

impl Ledger {
    /// Every line of every segment, each source's in its order: what an import moves into the usage tables. None for a ledger with no
    /// segment.
    ///
    /// # Errors
    /// `InvalidData` for a malformed line or an entry in a segment of another source; the file's own error when a segment cannot be read.
    pub fn lines(&self) -> Result<Vec<Line>, Error> {
        let mut lines = Vec::new();
        for source in [
            Source::AwakeLedger,
            Source::CgroupCpu,
            Source::NetEgress,
            Source::NetIngress,
            Source::RequestLedger,
            Source::TransactionLedger,
            Source::HeadStore,
            Source::AnswerLedger,
            Source::GateTimeouts,
        ] {
            lines.extend(self.parsed(&source)?.into_iter().flatten());
        }
        Ok(lines)
    }

    /// The lines of `source`'s segment, each checked to belong to it, or `None` when the file does not exist.
    pub(super) fn parsed(&self, source: &Source) -> Result<Option<Vec<Line>>, Error> {
        let Some(contents) = read_segment(self.segment(source))? else {
            return Ok(None);
        };
        let mut lines = Vec::new();
        for line in contents.lines() {
            lines.push(parse_line(source, line)?);
        }
        Ok(Some(lines))
    }
}

/// The contents of a segment, or `None` when the file does not exist.
fn read_segment(path: &Path) -> Result<Option<String>, Error> {
    match std::fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Parses one line of `source`'s segment and checks that its entry belongs to `source`.
fn parse_line(source: &Source, line: &str) -> Result<Line, Error> {
    let parsed: Line = serde_json::from_str(line).map_err(|err| Error::new(ErrorKind::InvalidData, err))?;
    if source_of(&parsed.entry) != *source {
        return Err(Error::new(ErrorKind::InvalidData, "a usage entry is in a segment of another source"));
    }
    Ok(parsed)
}
