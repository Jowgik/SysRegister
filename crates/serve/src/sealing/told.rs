//! A line the sealer tells the host, in its one form.

use super::untold::Untold;

/// The start of the line the sealer writes once it seals, before its interval.
const STARTED_HEAD: &str = "sealing sandbox and live walls every ";
/// The end of the line the sealer writes once it seals, after its interval.
const STARTED_TAIL: &str = " ms";
/// The start of the line that reports the bytes the head store uploaded, before their number.
const UPLOADED_HEAD: &str = "head store uploaded bytes ";

/// A line the sealer writes on its standard output, which the host agent that started it reads (`control::instance`): the one home of
/// the lines' form, written by `line` and read by `parse`. The sealer never appends to the usage ledger; the host agent appends what it
/// is told, for the product it started the sealer for (founder, 2026-12-16: "keep them as separate count").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    /// The sealer seals, one pass every this many milliseconds.
    Started(u128),
    /// The body bytes the head store uploaded since the last such line (`S3Heads::drained_uploads`), never none.
    Uploaded(u64),
}

impl Told {
    /// The line, without its end of line.
    #[must_use]
    pub fn line(self) -> String {
        match self {
            Self::Started(milliseconds) => format!("{STARTED_HEAD}{milliseconds}{STARTED_TAIL}"),
            Self::Uploaded(bytes) => format!("{UPLOADED_HEAD}{bytes}"),
        }
    }

    /// The `Told` one line's bytes write, its end of line included: a line cut off before its end is no `Told`.
    ///
    /// # Errors
    /// `NotText` when the bytes are no UTF-8; `Unknown` for a line of no form `line` writes, or one with no end of line; `NotANumber`
    /// when its number is no whole number.
    pub fn parse(bytes: &[u8]) -> Result<Self, Untold> {
        let text = std::str::from_utf8(bytes).map_err(|_not_text| Untold::NotText)?;
        let text = text.strip_suffix('\n').ok_or(Untold::Unknown)?;
        if let Some(number) = text.strip_prefix(UPLOADED_HEAD) {
            return number.parse().map(Self::Uploaded).map_err(|_not_a_number| Untold::NotANumber);
        }
        let number = text.strip_prefix(STARTED_HEAD).and_then(|rest| rest.strip_suffix(STARTED_TAIL)).ok_or(Untold::Unknown)?;
        number.parse().map(Self::Started).map_err(|_not_a_number| Untold::NotANumber)
    }
}
