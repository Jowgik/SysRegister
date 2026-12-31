//! The comparison of the units a refused act names, stored and made again.

use crate::recorded::{Act, Difference};
use crate::refusal::Refusal;
use crate::refusal_units::{RefusalSealRow, RefusalUnitRow};

impl Act {
    /// How the units `again`, the same act run again, names differ from the ones this act stored: the leaves of the rows, in the order of
    /// their lines, and the head of the block that seals them in the wall's log. That head holds the block before it, so two logs of equal
    /// heads are the same log to that block. The act's own block counts neither, so its head says nothing of them.
    ///
    /// # Errors
    /// The seal's refusal of a leaf's hash.
    pub(super) fn units_differ(&self, again: &Self) -> Result<Vec<Difference>, Refusal> {
        let mut differ = Vec::new();
        let (stored, made) = (self.unit_leaves()?, again.unit_leaves()?);
        if stored != made {
            differ.push(Difference::Units { stored, made });
        }
        let (stored, made) = (self.units_seal.as_ref().map(RefusalSealRow::head), again.units_seal.as_ref().map(RefusalSealRow::head));
        if stored != made {
            differ.push(Difference::UnitsSeal { stored, made });
        }
        Ok(differ)
    }

    /// The leaves of the act's unit rows, in the order of their lines.
    fn unit_leaves(&self) -> Result<Vec<[u8; 32]>, Refusal> {
        self.units.iter().map(RefusalUnitRow::leaf).collect()
    }
}
