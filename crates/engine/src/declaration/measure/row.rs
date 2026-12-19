//! A measure declaration as its stored row.

use crate::declaration::end::Declared;
use crate::declaration::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::line;
use std::marker::PhantomData;

/// A declaration of a measure stored: written once, never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasureRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) tx: Uuid,
    pub(super) line: i64,
    pub(super) measure: Uuid,
    pub(super) mark: PhantomData<M>,
}

impl<M> MeasureRow<M> {
    /// The declaration as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> MeasureRow<Read> {
        MeasureRow { wall: self.wall, tx: self.tx, line: self.line, measure: self.measure, mark: PhantomData }
    }

    /// What was declared.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

}

impl MeasureRow<Read> {
    /// A measure declaration read back from the store, its line through its own parser.
    ///
    /// # Errors
    /// The record unit's refusal when the line is below 1.
    pub fn stored(wall: Uuid, tx: Uuid, line: i64, measure: Uuid) -> Result<Self, Refusal> {
        Ok(Self { wall, tx, line: line::parse(line)?, measure, mark: PhantomData })
    }
}

impl<M> Declared for MeasureRow<M> {
    fn wall(&self) -> Uuid {
        self.wall
    }

    fn tx(&self) -> Uuid {
        self.tx
    }

    fn line(&self) -> i64 {
        self.line
    }
}
