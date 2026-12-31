//! Makes what the definitions declare for a project.

use crate::definitions::atom_word::AtomWord;
use crate::definitions::compiled::Compiled;
use crate::definitions::declared::Declared;
use crate::definitions::fact_file::FactFile;
use crate::definitions::refused::Refused;
use crate::definitions::whole_file::Definitions;
use crate::definitions::{Fault, deploy_order, transaction_def};
use crate::names::Names;
use crate::trigger_def;
use base::fact::FactType;
use base::id::Uuid;
use engine::declaration::fact::FactDeclaration;
use std::collections::{BTreeMap, BTreeSet};

impl Definitions {
    /// What the definitions make for the project `names` names: the fact names turned to attribute ids, each kind's body made by its
    /// atom's own door and each fact's declaration by the declaration unit's, so each part is held to the same checks as the same part
    /// made in Rust. `text` is the file's text, which the refusals take their lines from. No operation is pinned, so a trigger's call
    /// is refused `OperationNotPinned`; a deploy compiles with `compile_with`, the versions it declares or holds.
    ///
    /// # Errors
    /// `FactNameMalformed` for a fact's name; the kind unit's, the declaration unit's or the abstract unit's refusal, passed whole,
    /// each with the line and the field it names.
    pub fn compile(&self, names: &Names, text: &str) -> Result<Compiled, Refused> {
        self.compile_with(names, text, &BTreeMap::new())
    }

    /// What the definitions make, with `pinned` the version of each Operation kind the deploy declares or holds, by its name: a
    /// trigger's call pins to the version `pinned` gives its operation, refused `OperationNotPinned` when it gives none.
    ///
    /// # Errors
    /// As `compile`; `OperationNotPinned` for a trigger's call whose operation `pinned` gives no version of; `NestingCycle` for nested
    /// kinds of the file that come back to themselves through their inner kinds.
    pub fn compile_with(&self, names: &Names, text: &str, pinned: &BTreeMap<String, i64>) -> Result<Compiled, Refused> {
        let mut declarations: Vec<FactDeclaration> = Vec::new();
        let mut standing: BTreeSet<Uuid> = BTreeSet::new();
        let mut places: BTreeMap<Uuid, (usize, String)> = BTreeMap::new();
        let mut measures: Vec<(Uuid, String)> = Vec::new();
        let mut standing_measures: BTreeSet<Uuid> = BTreeSet::new();
        // Every fact the file declares, read once before any kind: a trigger lists facts by name and may be written before the kind
        // that declares them, so its facts are resolved against the whole file, never only against the kinds before it.
        let mut declared: BTreeSet<Uuid> = BTreeSet::new();
        for kind in &self.kinds {
            if kind.atom == AtomWord::Operation || kind.atom == AtomWord::Trigger {
                continue;
            }
            for fact in &kind.facts {
                let attribute = names.attribute(&fact.name).map_err(|refused| {
                    Refused::new(refused.fault(), 1, &format!("kinds.{}.{}", kind.name, fact.name)).lined(text, &[&kind.name, &fact.name])
                })?;
                let _new = declared.insert(attribute);
            }
        }
        // Every fact type the file declares, read once: an operation kind's time guard names the facts of the units its act touches.
        let fact_types: BTreeMap<&str, FactType> = self.kinds.iter().flat_map(|kind| kind.facts.iter().map(|fact| (fact.name.as_str(), fact.limits.fact_type()))).collect();
        let mut kinds = Vec::with_capacity(self.kinds.len());
        for kind in &self.kinds {
            let at = |fault: Fault, field: &str| Refused::new(fault, 1, &format!("kinds.{}.{field}", kind.name)).lined(text, &[&kind.name, field]);
            // Rules are an entity's, an agent's or a membership kind's, over its node (ADR 0020): the units of every other atom keep the
            // rules of their own part.
            if kind.rules.is_some() {
                match kind.atom {
                    AtomWord::Entity | AtomWord::Agent | AtomWord::Membership => {}
                    AtomWord::Transaction | AtomWord::Operation | AtomWord::Trigger => return Err(at(Fault::ShapeWrong, "rules")),
                }
            }
            // An operation kind names no state and no facts of its own: its file part is the whole body, made by the operation atom's
            // own door (`operation_def`), so it is read before the state and the facts every other atom states.
            if kind.atom == AtomWord::Operation {
                let part = kind.operation.as_ref().ok_or_else(|| at(Fault::ShapeWrong, "operation"))?;
                let (class, body) = part.compile_with(names, text, &fact_types)?;
                kinds.push(Declared { class, name: kind.name.clone(), body, facts: Vec::new(), measures: Vec::new() });
                continue;
            }
            // A trigger kind names no state either: its file part is the whole body, made by the trigger atom's own door
            // (`trigger_def`), its call pinned to the version the deploy declares or holds (`pinned`).
            if kind.atom == AtomWord::Trigger {
                let part = kind.trigger.as_ref().ok_or_else(|| at(Fault::ShapeWrong, "trigger"))?;
                let view = trigger_def::Standing::new(names, &declared, pinned, text);
                let made = part.make(&view).map_err(|failed| {
                    let fault = match failed.trouble() {
                        trigger_def::Trouble::OperationNotPinned => Fault::OperationNotPinned,
                        trigger_def::Trouble::Definitions(fault) => fault,
                        trigger_def::Trouble::Kind(refusal) => Fault::Kind(refusal),
                    };
                    Refused::new(fault, failed.line(), failed.field())
                })?;
                kinds.push(Declared { class: made.class(), name: kind.name.clone(), body: made.bytes().to_vec(), facts: made.facts().to_vec(), measures: Vec::new() });
                continue;
            }
            let state = names.attribute(&kind.state).map_err(|refused| at(refused.fault(), "state"))?;
            let marked = kind.state_fact().map(FactFile::mark).ok_or_else(|| at(Fault::StateFactMissing, "state"))?;
            for fact in &kind.facts {
                let attribute = names.attribute(&fact.name).map_err(|refused| at(refused.fault(), &fact.name))?;
                if standing.insert(attribute) {
                    let stated = self.stated.get(&fact.name).ok_or_else(|| at(Fault::FactNameUnknown, &fact.name))?;
                    let _first = places.insert(attribute, (declarations.len(), fact.name.clone()));
                    declarations.push(FactDeclaration::of(attribute, stated).map_err(|refusal| at(Fault::Fact(refusal), &fact.name))?);
                }
            }
            let mut own: Vec<Uuid> = Vec::new();
            for name in kind.measure_names() {
                let measure = names.measure(name).map_err(|refused| at(refused.fault(), "value"))?;
                own.push(measure);
                if standing_measures.insert(measure) {
                    measures.push((measure, String::from(name)));
                }
            }
            let (class, body) = match kind.atom {
                AtomWord::Entity => Self::entity(kind, names, state, marked).map_err(|fault| at(fault, "facts"))?,
                AtomWord::Agent => Self::agent(kind, names, state, marked).map_err(|fault| at(fault, "facts"))?,
                AtomWord::Transaction => transaction_def::transaction(kind, names).map_err(|fault| at(fault, "effects"))?,
                AtomWord::Membership => Self::membership(kind, names, state, marked).map_err(|fault| at(fault, "membership"))?,
                AtomWord::Operation => return Err(at(Fault::ShapeWrong, "operation")),
                AtomWord::Trigger => return Err(at(Fault::ShapeWrong, "trigger")),
            };
            kinds.push(Declared { class, name: kind.name.clone(), body, facts: kind.facts.iter().map(|fact| fact.name.clone()).collect(), measures: own });
        }
        // A nested kind is declared after the kinds it nests, whatever order the file lists them in; a ring of them is refused here.
        let ranks = deploy_order::ranked(&kinds, text)?;
        Ok(Compiled { declarations, places, kinds, ranks, measures })
    }
}
