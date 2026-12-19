//! The pinned folding tables.

use crate::refusal::Refusal;

/// The folding table an ignoring-case comparison uses: the pinned mappings from a character to the one it compares equal to. Each
/// table is a case of this enum, numbered once so it is written into a sealed kind version by its number and never by text. The
/// table's mappings are written below as the one `match` each, so no list of pairs is stored (ban 19) and no library's Unicode
/// data is read at run time.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FoldTable {
    /// The ASCII letters `A` to `Z`, with every other character compared as it stands.
    Ascii,
    /// The ASCII letters, and the Latin-1 capital letters `À` to `Þ` (except `×`), each folded to its small form. One table more
    /// than `Ascii`, so a later engine release can pin it for new declarations while an old version keeps the table it sealed
    /// (founder-rulings.md, 2026-11-29: "the folding table a comparison uses is pinned and sealed with the kind version").
    Latin1,
}

base::numbered!(FoldTable, number, Refusal::ComparisonUnknown, Ascii = 1, Latin1 = 2);

impl FoldTable {
    /// The table a new declaration of ignoring case pins: the latest this engine release ships. A kind version pins the one it is
    /// declared with, so a later release's newest table changes no version already sealed.
    pub const LATEST: Self = Self::Latin1;

    /// `text` with every character folded by this table, the bytes a comparison of it holds.
    #[must_use]
    pub fn fold(&self, text: &str) -> String {
        match self {
            Self::Ascii => text.chars().map(ascii).collect(),
            Self::Latin1 => text.chars().map(latin1).collect(),
        }
    }
}

/// The ASCII fold: `A` to `Z` to the small letter, every other character as it stands.
fn ascii(character: char) -> char {
    match character {
        'A' => 'a', 'B' => 'b', 'C' => 'c', 'D' => 'd', 'E' => 'e', 'F' => 'f', 'G' => 'g',
        'H' => 'h', 'I' => 'i', 'J' => 'j', 'K' => 'k', 'L' => 'l', 'M' => 'm', 'N' => 'n',
        'O' => 'o', 'P' => 'p', 'Q' => 'q', 'R' => 'r', 'S' => 's', 'T' => 't', 'U' => 'u',
        'V' => 'v', 'W' => 'w', 'X' => 'x', 'Y' => 'y', 'Z' => 'z',
        other => other,
    }
}

/// The Latin-1 fold: the ASCII letters, and `À` to `Þ` (except `×`) to the small letter of the Latin-1 table; every other character
/// as it stands.
fn latin1(character: char) -> char {
    match character {
        'À' => 'à', 'Á' => 'á', 'Â' => 'â', 'Ã' => 'ã', 'Ä' => 'ä', 'Å' => 'å', 'Æ' => 'æ', 'Ç' => 'ç',
        'È' => 'è', 'É' => 'é', 'Ê' => 'ê', 'Ë' => 'ë', 'Ì' => 'ì', 'Í' => 'í', 'Î' => 'î', 'Ï' => 'ï',
        'Ð' => 'ð', 'Ñ' => 'ñ', 'Ò' => 'ò', 'Ó' => 'ó', 'Ô' => 'ô', 'Õ' => 'õ', 'Ö' => 'ö',
        'Ø' => 'ø', 'Ù' => 'ù', 'Ú' => 'ú', 'Û' => 'û', 'Ü' => 'ü', 'Ý' => 'ý', 'Þ' => 'þ',
        other => ascii(other),
    }
}
