//! The one home of blank text (founder-rulings.md#transaction, "yes. needs reason"; founder, 2026-11-14: "Invisible is blank"): a text
//! with no character a reader can see is blank. The custom key and the transaction's reason both refuse blank text by this
//! module, and nothing else holds a list of its own. What shows nothing is three Unicode sets, each named here character by
//! character or range by range so no library version changes it: `White_Space`, the controls (general category Cc), and
//! `Default_Ignorable_Code_Point` (the format characters a renderer shows as nothing). Each set is a pattern of one `matches!`,
//! so no list is stored and no character is searched for. It is a property of text, owned by no atom: it lives at the crate
//! root, beside the other properties, so the transaction's reason rule reads no other atom's module (audit O9).

/// True when `character` is white space: the Unicode `White_Space` property.
#[must_use]
pub const fn is_white_space(character: char) -> bool {
    matches!(
        character,
        '\u{0009}' | '\u{000A}' | '\u{000B}' | '\u{000C}' | '\u{000D}' | '\u{0020}' | '\u{0085}' | '\u{00A0}' | '\u{1680}'
            | '\u{2000}' | '\u{2001}' | '\u{2002}' | '\u{2003}' | '\u{2004}' | '\u{2005}' | '\u{2006}' | '\u{2007}' | '\u{2008}'
            | '\u{2009}' | '\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

/// True when `character` shows nothing: white space, a control (Unicode general category Cc, the first two ranges) or a
/// character a renderer shows as nothing (the Unicode `Default_Ignorable_Code_Point` property, `DerivedCoreProperties.txt`, the
/// rest).
#[must_use]
pub const fn shows_nothing(character: char) -> bool {
    is_white_space(character)
        || matches!(
            character,
            '\u{0000}'..='\u{001F}'
                | '\u{007F}'..='\u{009F}'
                | '\u{00AD}'..='\u{00AD}'
                | '\u{034F}'..='\u{034F}'
                | '\u{061C}'..='\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'..='\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'..='\u{FEFF}'
                | '\u{FFA0}'..='\u{FFA0}'
                | '\u{FFF0}'..='\u{FFF8}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}

/// True when the text is empty or no character of it shows.
#[must_use]
pub fn is_blank(text: &str) -> bool {
    text.chars().all(shows_nothing)
}
