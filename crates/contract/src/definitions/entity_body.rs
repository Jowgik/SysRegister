//! Makes the body of an entity kind.

use crate::definitions::kind_file::KindFile;
use crate::definitions::whole_file::Definitions;
use crate::definitions::{Fault, rule_def, transaction_def};
use crate::names::Names;
use base::id::Uuid;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Body, Class as KindClass};
use unit::unique::Comparison;

impl Definitions {
    /// The body of an entity kind and its class.
    pub(super) fn entity(kind: &KindFile, names: &Names, state: Uuid, marked: Sensitivity) -> Result<(KindClass, Vec<u8>), Fault> {
        let mut body = transaction_def::valued(Entity::new(state, &kind.first, marked, kind.access.access()).map_err(Fault::Kind)?, kind, names)?;
        for fact in kind.facts.iter().filter(|fact| fact.name != kind.state) {
            let attribute = names.attribute(&fact.name).map_err(|refused| refused.fault())?;
            body = body.with(attribute, fact.mark()).map_err(Fault::Kind)?;
            if let Some(comparison) = &fact.unique {
                let compared = Comparison::named(comparison).ok_or(Fault::ComparisonUnknown)?;
                body = body.unique_by(attribute, compared).map_err(Fault::Kind)?;
            }
        }
        for step in &kind.steps {
            body = body.then(&step.from, &step.to).map_err(Fault::Kind)?;
        }
        body = kind.linking(body, names)?;
        for rule in kind.rules.iter().flatten() {
            body = body.ruled(rule.rule(&rule_def::listed(&kind.facts), names)?).map_err(Fault::Kind)?;
        }
        body.satisfiable().map_err(Fault::Kind)?;
        let mut bytes = Vec::new();
        body.put(&mut bytes);
        Ok((KindClass::Entity, bytes))
    }
}
