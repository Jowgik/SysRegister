//! Makes the operation kinds the file declares, before any other kind.

use crate::definitions::Fault;
use crate::definitions::atom_word::AtomWord;
use crate::definitions::declared::Declared;
use crate::definitions::refused::Refused;
use crate::definitions::whole_file::Definitions;
use crate::names::Names;
use base::fact::FactType;
use std::collections::BTreeMap;

impl Definitions {
    /// The operation kinds the file declares, made by the operation atom's own door, in the file's order: what the deploy compiles
    /// and declares before it compiles a trigger kind, so a trigger's call pins to a version the deploy declares or holds.
    ///
    /// # Errors
    /// `ShapeWrong` for an operation kind with no operation part; the operation atom's or a fact name's refusal, passed whole, each
    /// with the line and the field it names.
    pub fn operations(&self, names: &Names, text: &str) -> Result<Vec<Declared>, Refused> {
        let fact_types: BTreeMap<&str, FactType> = self.kinds.iter().flat_map(|kind| kind.facts.iter().map(|fact| (fact.name.as_str(), fact.limits.fact_type()))).collect();
        let mut operations = Vec::new();
        for kind in &self.kinds {
            if kind.atom == AtomWord::Operation {
                let at = |fault: Fault, field: &str| Refused::new(fault, 1, &format!("kinds.{}.{field}", kind.name)).lined(text, &[&kind.name, field]);
                let part = kind.operation.as_ref().ok_or_else(|| at(Fault::ShapeWrong, "operation"))?;
                let (class, body) = part.compile_with(names, text, &fact_types)?;
                operations.push(Declared { class, name: kind.name.clone(), body, facts: Vec::new(), measures: Vec::new() });
            }
        }
        Ok(operations)
    }
}
