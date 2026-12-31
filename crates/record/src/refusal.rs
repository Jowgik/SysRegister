//! Every refusal the record unit gives: one variant per cause, each with its own code (`JG3xx`). A refusal of the abstract
//! unit passes up whole in `Unit`, keeping its own code (`JG2xx`). A refusal is a value, never a panic and never a string
//! (founder-rulings.md#no-sql-and-strict-code).

use base::refusal::Refusal as UnitRefusal;
use base::words::Said;

/// Why the record unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused (an id, a time, a leaf, a stored row).
    Unit(UnitRefusal),
    /// A sum or difference of amounts passes the range of an amount.
    AmountOverflow,
    /// A line number is below 1.
    LineBelowOne,
    /// A line number has no next.
    LineOverflow,
    /// A count of a row's parts (paths, facts) does not fit 64 bits.
    CountOverflow,
    /// A version is below 1.
    VersionBelowOne,
    /// A version has no next.
    VersionOverflow,
    /// A version follows the version of another unit or another wall.
    VersionOfAnotherUnit,
    /// A version records no change: nothing changes without a transaction, and a transaction exists only when something
    /// changes (rule 1).
    VersionWithoutChange,
    /// Two facts of one start or one change state one attribute: an atom's facts are held in the one order of
    /// `base::fact::ordered`, each attribute once.
    FactAttributeRepeated,
    /// A holding goes below zero where its unit may not owe (rule 4).
    HoldingBelowZero,
    /// A holding goes above zero where its unit may not hold (rule 4).
    HoldingAboveZero,
    /// A start misses a fact its declaration requires: the engine checks it, the core sets no least count of facts
    /// (founder, 2026-11-12, on JG314: "retire? update.").
    StartWithoutFact,
    /// A row belongs to another wall, unit or transaction than the one it is given to.
    RowForeign,
    /// A fact, a holding or a version names a unit that has no start in its wall (connected).
    UnitUnknown,
    /// A start names a unit that already has one: a unit starts once.
    UnitAlreadyStarted,
    /// A stored version is not the version its unit's chain makes again: the version before it, held to its own chain, and
    /// its own stored changes, at its own time, give another row.
    VersionNotOfItsChain,
    /// An act of an agent lowers or restates a unit that another agent owns, with no authority from its owner (the individual
    /// wall, docs/design/individual-wall.md): inside one wall a unit is changed only by its owner or by an agent its owner
    /// gave authority to.
    UnitNotYours,
    /// A stored or stated stance number names no stance.
    StanceUnknown,
    /// A stored or stated permit number names no permit.
    PermitUnknown,
    /// A stored start holds its mod's class without its body, or its body without its class: no mod the engine writes.
    ModHalfStored,
    /// A stored or stated mod case number names no case: a unit is unmodded or modded.
    ModdingUnknown,
}

impl From<UnitRefusal> for Refusal {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Unit(refusal)
    }
}

impl From<base::fact::Repeated> for Refusal {
    fn from(repeated: base::fact::Repeated) -> Self {
        match repeated {
            base::fact::Repeated::Attribute => Self::FactAttributeRepeated,
        }
    }
}

// JG315, a start with no line of value, was retired when the founder ruled value no required property of a unit
// (founder-rulings.md#atoms-and-units, 2026-11-12). JG308, a version dated before the last, was the time unit's JG204
// (`time::Last::admit`, the one home of the rule) and is not reissued. JG323, a line of value in a measure its unit stated
// no holding in at its start, was retired when a holding came to change only by the paths of a transaction (design.md,
// section 5): there is no line of value and no holding stated at a start, so a path opens the holding it first reaches.
// JG300, JG302, JG303 and JG317 to JG320, the refusals of an amount's minor units and of a fact's value, are the base crate's,
// with the same codes: a fact and an amount are properties every atom stands on (founder-rulings.md#what-jowgik-is).
base::coded! {
    Refusal passes [Unit = 1]
    AmountOverflow = base::Code::AmountOverflow,
    LineBelowOne = base::Code::LineBelowOne,
    LineOverflow = base::Code::LineOverflow,
    CountOverflow = base::Code::RecordCountOverflow,
    VersionBelowOne = base::Code::VersionBelowOne,
    VersionOverflow = base::Code::VersionOverflow,
    VersionOfAnotherUnit = base::Code::VersionOfAnotherUnit,
    VersionWithoutChange = base::Code::RecordVersionWithoutChange,
    FactAttributeRepeated = base::Code::RecordFactAttributeRepeated,
    HoldingBelowZero = base::Code::HoldingBelowZero,
    HoldingAboveZero = base::Code::HoldingAboveZero,
    StartWithoutFact = base::Code::StartWithoutFact,
    RowForeign = base::Code::RowForeign,
    UnitUnknown = base::Code::RecordUnitUnknown,
    UnitAlreadyStarted = base::Code::UnitAlreadyStarted,
    VersionNotOfItsChain = base::Code::VersionNotOfItsChain,
    UnitNotYours = base::Code::UnitNotYours,
    StanceUnknown = base::Code::StanceUnknown,
    PermitUnknown = base::Code::PermitUnknown,
    ModdingUnknown = base::Code::ModdingUnknown,
    ModHalfStored = base::Code::ModHalfStored,
}

impl Refusal {
    /// What the refusal says and the next step: the abstract unit's words for a refusal it passes up; the record unit writes none for
    /// its own codes.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::AmountOverflow
            | Self::LineBelowOne
            | Self::LineOverflow
            | Self::CountOverflow
            | Self::VersionBelowOne
            | Self::VersionOverflow
            | Self::VersionOfAnotherUnit
            | Self::VersionWithoutChange
            | Self::FactAttributeRepeated
            | Self::HoldingBelowZero
            | Self::HoldingAboveZero
            | Self::StartWithoutFact
            | Self::RowForeign
            | Self::UnitUnknown
            | Self::UnitAlreadyStarted
            | Self::VersionNotOfItsChain
            | Self::UnitNotYours
            | Self::StanceUnknown
            | Self::PermitUnknown
            | Self::ModHalfStored
            | Self::ModdingUnknown => Said::Unsaid,
        }
    }
}

#[cfg(test)]
mod passage {
    use super::Refusal;
    use base::Passed;
    use base::refusal::Refusal as UnitRefusal;
    use support::failure::{Failure, same};

    #[test]
    fn correct_a_refusal_reads_back_from_its_pass_path_and_number_exactly() -> Result<(), Failure> {
        for refusal in [Refusal::AmountOverflow, Refusal::Unit(UnitRefusal::CodeUnknown)] {
            let read = Refusal::from_passage(&refusal.passage(), refusal.number());
            same("the refusal read back", &read, &Ok(refusal))?;
        }
        let path = Refusal::Unit(UnitRefusal::CodeUnknown).passage();
        same("the path", path.as_slice(), &[1])?;
        let own = Refusal::AmountOverflow.number();
        for (path, number) in [(&[1, 1][..], own), (&[0, 1][..], own), (&[1][..], own), (&[2][..], own)] {
            let read = Refusal::from_passage(path, number);
            same("the refusal of a path that is no refusal's", &read, &Err(UnitRefusal::CodeUnknown)).map_err(|failure| failure.within(&(path, number)))?;
        }
        Ok(())
    }
}
