//! The nodes a start's links expand to.

use crate::body::refusal::Refusal;
use crate::body::start::{LinkedBody, StartBody};
use crate::kind_rules::kinds::WallKinds;
use crate::refusal::Refusal as EngineRefusal;
use base::fact::Need;
use base::id::{self, Uuid};
use record::start::Under;
use std::collections::BTreeMap;
use unit::links::Begins;

/// A node a link of a start expands to, as its kind's declaration and the start's body give it: the kind the linked unit must be, the unit,
/// the state the node begins in with the attribute it is stated by, and the kind the node is realized under.
#[derive(Debug)]
pub struct Expansion {
    pub(super) kind: String,
    pub(super) target: Uuid,
    pub(super) begins: String,
    pub(super) state: Uuid,
    pub(super) under: Under,
}

impl StartBody {
    /// The nodes the start's links expand to, in the order of the kind's link fields, from the links the wall holds for the kind in
    /// force (design.md 4.2: the wall writer expands an operation from the declaration version it holds). Every link the body names is
    /// one the kind declares, once; every required link the kind declares is named.
    ///
    /// # Errors
    /// `LinkFieldUnknown`, `LinkFieldRepeated`, `LinkRequiredMissing`, `LinkStateUnnamed`; `UnitOfNoKindInForce` for a kind or a node
    /// kind the wall does not hold; the abstract unit's refusal of a unit's id or a state's text.
    pub(super) fn expansion(&self, kinds: &WallKinds) -> Result<Vec<Expansion>, EngineRefusal> {
        let declared = kinds.links_of(&self.kind)?;
        // A body signed before contract 9 names no list: it names no link.
        let named: &[LinkedBody] = match &self.links {
            Some(links) => links,
            None => &[],
        };
        let mut asked: BTreeMap<&str, Uuid> = BTreeMap::new();
        for link in named {
            if declared.of(&link.field).is_none() {
                return Err(Refusal::LinkFieldUnknown.into());
            }
            if asked.insert(link.field.as_str(), id::parse(&link.unit)?).is_some() {
                return Err(Refusal::LinkFieldRepeated.into());
            }
        }
        let mut expansions = Vec::with_capacity(asked.len());
        for (field, link) in declared.each() {
            match (asked.get(field), link.need()) {
                (Some(target), _need) => {
                    let begins = match link.begins() {
                        Begins::In(state) => state.clone(),
                        Begins::Unnamed => return Err(Refusal::LinkStateUnnamed.into()),
                    };
                    let (under, state) = kinds.node_kind(link.through())?;
                    expansions.push(Expansion { kind: String::from(link.target()), target: *target, begins, state, under });
                }
                (None, Need::Required) => return Err(Refusal::LinkRequiredMissing.into()),
                (None, Need::Optional) => {}
            }
        }
        Ok(expansions)
    }
}
