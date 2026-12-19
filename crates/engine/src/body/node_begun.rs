//! A node an act begins, on the wire.

use crate::body::act_fact::ActFactBody;
use crate::body::kind::KindBody;
use crate::body::member::MemberBody;
use crate::refusal::Refusal as EngineRefusal;
use base::id::{self, Uuid};
use node::fact::Ask;
use node::link::{Beginning, Held as _};
use record::start::Under;
use serde::Deserialize;

/// A node the act begins: its first member, the others that join it as it begins, the facts it states and its kind.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeBegunBody {
    first: MemberBody,
    others: Vec<MemberBody>,
    facts: Vec<ActFactBody>,
    kind: KindBody,
}

impl NodeBegunBody {
    /// The node begun at `position` among those transaction `tx` of `wall` begins, through the node unit's door of a begun node.
    pub(super) fn beginning(&self, wall: Uuid, tx: Uuid, position: usize) -> Result<Beginning, EngineRefusal> {
        let others = self.others.iter().map(|each| each.named().map(|named| named.member())).collect::<Result<Vec<_>, _>>()?;
        let facts = self.facts.iter().map(|fact| Ok(Ask::Fact { attribute: id::parse(&fact.attribute)?, value: fact.value.value()? })).collect::<Result<Vec<_>, EngineRefusal>>()?;
        Ok(Beginning::restored(wall, tx, position, self.first.named()?.member(), &others, facts, Under::of(&self.kind.name, self.kind.version)?)?)
    }
}
