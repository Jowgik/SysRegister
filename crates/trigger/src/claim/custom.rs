//! The custom key of an act.

use crate::refusal::Refusal;
use base::blank;
use base::id::Uuid;
use base::leaf::Field;

/// The longest custom key, in bytes: the one number of the rule, also the bound of the table's check.
pub const CUSTOM_LONGEST: u8 = 255;

/// The custom key of an act: the origin's own key for one act, so a retry with it is the same trigger, or that it has none.
/// A key is held to its one check (`checked`) at every door of a claim and a signer: 1 to 255 bytes, not blank, holding no NUL.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Custom {
    /// The claim names no custom key.
    Absent,
    /// The claim's custom key, as outside text.
    Key(String),
}

impl Custom {
    /// The key held to its one check.
    ///
    /// # Errors
    /// `CustomKeyLength` when the key is empty or longer than 255 bytes; `CustomKeyBlank` when it is only white space;
    /// `TextHoldsNul` (the abstract unit's) when it holds a NUL character.
    pub(super) fn checked(self) -> Result<Self, Refusal> {
        match self {
            Self::Absent => Ok(Self::Absent),
            Self::Key(text) if !(1..=usize::from(CUSTOM_LONGEST)).contains(&text.len()) => Err(Refusal::CustomKeyLength),
            Self::Key(text) if blank::is_blank(&text) => Err(Refusal::CustomKeyBlank),
            Self::Key(text) => {
                let _column = base::text::column(&text)?;
                Ok(Self::Key(text))
            }
        }
    }

    /// The key of a claim asked by its own id `claim`, as text: the one form of a custom key the front and the `jowgik` command
    /// give, so the same claim is the same ask. It is checked at the door of the claim or signer it is given to.
    #[must_use]
    pub fn claimed(claim: Uuid) -> Self {
        Self::Key(claim.to_string())
    }

    /// The key a stored column holds, the column read as text or absent: the one place an absent column becomes `Absent`.
    /// It is checked at the door of the claim it is read into.
    #[must_use]
    pub fn stored(column: Option<&str>) -> Self {
        match column {
            None => Self::Absent,
            Some(key) => Self::Key(key.to_owned()),
        }
    }

    /// The key as a field of a leaf: absent is its own field.
    pub(crate) fn field(&self) -> Field<'_> {
        match self {
            Self::Absent => Field::Absent,
            Self::Key(key) => Field::Text(key.into()),
        }
    }
}

// Each custom key case's number, as a stored command holds it: given once, read back by `CustomCase::from_number`.
base::numbered!(data Custom, number, CustomCase, Refusal::CustomUnknown, Custom::Absent = 1 as Absent, Custom::Key(_) = 2 as Key);
