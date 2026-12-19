//! Ending a fact declaration.

use super::FactEndRow;
use crate::declaration::Declarations;
use crate::declaration::end::{Endable, Ending, ended};
use crate::declaration::fact::row::FactDeclarationRow;
use crate::declaration::refusal::Refusal as DeclarationRefusal;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use std::collections::BTreeMap;

impl Endable for FactDeclarationRow<Read> {
    type End = FactEndRow<Read>;
    type Used = FactRow<Read>;
    const IN_USE: DeclarationRefusal = DeclarationRefusal::DeclarationInUse;
    const REPEATED: DeclarationRefusal = DeclarationRefusal::AttributeAlreadyDeclared;

    fn key(&self) -> Uuid {
        self.declaration.attribute
    }

    fn end(made: &mut Declarations, ending: &Ending, declared: Option<&Self>, ended: &BTreeMap<Ending, FactEndRow<Read>>, used: &[FactRow<Read>]) -> Result<(), DeclarationRefusal> {
        FactEndRow::made(made, ending, declared, ended, used)
    }
}

ended!(FactEndRow, FactDeclarationRow<Read>, fact_ends);
