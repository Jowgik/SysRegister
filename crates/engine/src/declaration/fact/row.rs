//! A fact declaration as its stored row.

use super::declaration::FactDeclaration;
use super::stated::StatedLimits;
use crate::declaration::end::Declared;
use crate::declaration::refusal::FactRefusal as Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::line;
use std::marker::PhantomData;

/// A fact declaration stored: written once, never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactDeclarationRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) tx: Uuid,
    pub(super) line: i64,
    pub(super) declaration: FactDeclaration,
    pub(super) mark: PhantomData<M>,
}

impl<M> FactDeclarationRow<M> {
    /// The declaration as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> FactDeclarationRow<Read> {
        FactDeclarationRow { wall: self.wall, tx: self.tx, line: self.line, declaration: self.declaration.clone(), mark: PhantomData }
    }


    /// The declaration.
    #[must_use]
    pub const fn declaration(&self) -> &FactDeclaration {
        &self.declaration
    }

}

impl FactDeclarationRow<Read> {
    /// A declaration row read back from the store: its place, and the attribute and limits as stated in the row, held to
    /// the rules of a stated declaration and the line to its own parser.
    ///
    /// # Errors
    /// The refusals of `FactDeclaration::parse`; the record unit's refusal when the line is below 1.
    pub fn stored(wall: Uuid, tx: Uuid, line: i64, attribute: Uuid, stated: &StatedLimits) -> Result<Self, Refusal> {
        Ok(Self { wall, tx, line: line::parse(line)?, declaration: FactDeclaration::of(attribute, stated)?, mark: PhantomData })
    }
}

impl<M> Declared for FactDeclarationRow<M> {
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
