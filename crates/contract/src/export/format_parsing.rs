//! Reads an export's format from its query.

use crate::export::format::{FORMAT, Format};
use crate::refusal::Refusal;

impl Format {
    /// The format the export's query names: none, or `format=1`, is format 1; `format=2` is format 2.
    ///
    /// # Errors
    /// `QueryValueWrong` for any other query.
    pub fn parse(query: Option<&str>) -> Result<Self, Refusal> {
        let Some(asked) = query else {
            return Ok(Self::Tables);
        };
        let (key, value) = asked.split_once('=').ok_or(Refusal::QueryValueWrong)?;
        if key != FORMAT {
            return Err(Refusal::QueryValueWrong);
        }
        if value == "1" {
            Ok(Self::Tables)
        } else if value == "2" {
            Ok(Self::SignedHistory)
        } else {
            Err(Refusal::QueryValueWrong)
        }
    }
}
