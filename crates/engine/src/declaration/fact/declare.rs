//! The fact declarations a transaction makes.

use super::declaration::FactDeclaration;
use super::end::FactEndRow;
use super::row::FactDeclarationRow;
use crate::declaration::Declarations;
use crate::declaration::end::{Endable, Ending};
use crate::declaration::refusal::{FactRefusal as Refusal, Refusal as DeclarationRefusal};
use base::id::Uuid;
use base::mark::Read;
use record::line;
use std::collections::BTreeMap;
use std::marker::PhantomData;

impl FactDeclarationRow {
    /// The declaration `tx` states at `line`, made once among the declarations that stand and those its transaction made
    /// already: the wall has not declared the attribute. A row is made only by this check, through `Declarations::fact`, or
    /// read back from the store.
    fn declare(standing: &BTreeMap<Uuid, FactDeclarationRow<Read>>, made: &BTreeMap<Uuid, Self>, wall: Uuid, tx: Uuid, line: i64, declaration: FactDeclaration) -> Result<Self, Refusal> {
        if standing.contains_key(&declaration.attribute) || made.contains_key(&declaration.attribute) {
            return Err(DeclarationRefusal::AttributeAlreadyDeclared.into());
        }
        // The row is the declaration without its name, as the table holds it and a read gives it back: the name is the command's.
        Ok(Self { wall, tx, line, declaration: FactDeclaration { name: None, ..declaration }, mark: PhantomData })
    }
}

/// The fact declarations a transaction makes.
impl Declarations {
    /// The declaration of `declaration`'s attribute this transaction states at its next line, among the wall's declarations
    /// of the attribute the engine read (`declared`) and the ends it read for them (`ended`).
    ///
    /// # Errors
    /// `AttributeAlreadyDeclared` when a declaration of the attribute stands or this transaction made one; the record unit's
    /// `LineOverflow`.
    pub fn fact(&mut self, declared: Vec<FactDeclarationRow<Read>>, ended: &BTreeMap<Ending, FactEndRow<Read>>, declaration: FactDeclaration) -> Result<(), Refusal> {
        let standing = FactDeclarationRow::<Read>::standing(self.wall, declared, ended)?;
        let line = line::take(&mut self.fact_line)?;
        let row = FactDeclarationRow::declare(&standing, &self.facts, self.wall, self.tx, line, declaration)?;
        let _first = self.facts.insert(row.declaration.attribute, row);
        Ok(())
    }
}
