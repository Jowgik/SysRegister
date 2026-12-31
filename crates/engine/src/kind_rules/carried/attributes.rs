//! Names the attributes an act that carries a kind version states.

use crate::kind_rules::refusal::Rule;
use base::id::Uuid;

/// The attribute that says which of the two acts this is, by its number (`Act::number`).
pub(super) const ACT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0101);
/// The project that declared the version.
pub(super) const PROJECT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0102);
/// The kind's name.
pub(super) const NAME: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0103);
/// The version's number.
pub(super) const VERSION: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0104);
/// The class number of the body.
pub(super) const CLASS: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0105);
/// The body as the codec wrote it.
pub(super) const BODY: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0106);

/// The project's declaring act as its wall sealed it, whole (`Declaring`), each table of its block named by its number: stated by a
/// move (founder, 2026-11-20, "build b"), the act that declared the version moved to, and by a rollback's declaration, the act that declared
/// the version restored.
pub(super) const DECLARING: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0107);

/// The number of the earlier version whose body the version restores: stated by a rollback only, by its declaration and by its moves.
pub(super) const RESTORES: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_010b);

/// The eight attributes an act that carries a version states, one case each, so `built_in` pairs each with its limits by a match the
/// compiler holds whole and `owns` answers by a match, never by searching a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carrying {
    /// `ACT`.
    Act,
    /// `PROJECT`.
    Project,
    /// `NAME`.
    Name,
    /// `VERSION`.
    Version,
    /// `CLASS`.
    Class,
    /// `BODY`.
    Body,
    /// `DECLARING`.
    Declaring,
    /// `RESTORES`.
    Restores,
}

base::numbered!(Carrying, number, Rule::BodyMalformed, Act = 1, Project = 2, Name = 3, Version = 4, Class = 5, Body = 6, Declaring = 7, Restores = 8);

impl Carrying {
    /// Every case once, in the order the built-in declarations number them: read from the one numbering (`from_number`) from 1
    /// until a number names no case, so no list of the cases is stored beside the type (ban 19).
    pub fn each() -> impl Iterator<Item = Self> {
        (1_i64..).map(Self::from_number).take_while(Result::is_ok).flatten()
    }

    /// The attribute the case is stated by.
    pub(super) const fn attribute(self) -> Uuid {
        match self {
            Self::Act => ACT,
            Self::Project => PROJECT,
            Self::Name => NAME,
            Self::Version => VERSION,
            Self::Class => CLASS,
            Self::Body => BODY,
            Self::Declaring => DECLARING,
            Self::Restores => RESTORES,
        }
    }
}
