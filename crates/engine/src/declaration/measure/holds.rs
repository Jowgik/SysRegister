//! Whether a unit may hold value in a measure.

use crate::declaration::Terms;
use crate::declaration::refusal::Refusal;
use base::id::Uuid;

/// The measures a unit holds value in: the measure declarations that stand.
impl Terms {
    /// Whether a unit may hold value in `measure`.
    ///
    /// # Errors
    /// `MeasureNotDeclared` when no declaration stands for the measure (JG068).
    pub fn holds(&self, measure: Uuid) -> Result<(), Refusal> {
        if self.measures.contains_key(&measure) { Ok(()) } else { Err(Refusal::MeasureNotDeclared) }
    }
}
