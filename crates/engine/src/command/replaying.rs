//! Opens the sealed personal values of a stored command for planning, in the order the stored form wrote them.

use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::bytes::Marks;
use crate::command::changing::{Changed, Changing};
use crate::command::fact_ask::FactAsk;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::command::whole::Command;
use crate::grant::Naming;
use crate::keys::{ValueId, WrapKey};
use crate::kind_rules::kinds::WallKinds;
use crate::refusal::Refusal;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use node::fact::Ask;
use node::link::{Asked, Beginning};
use std::collections::{BTreeMap, BTreeSet};

/// One walk over a stored command's values, with the copy number each value's identity has reached, as `Numbering` and `encode_sealed`
/// numbered it.
#[derive(Debug)]
pub struct Walk<'a, F> {
    wrap: &'a WrapKey,
    declared: &'a F,
    sensitive: &'a BTreeSet<Uuid>,
    wall: Uuid,
    tx: Uuid,
    copies: BTreeMap<ValueId, u64>,
}

impl<F> Walk<'_, F>
where
    F: Fn(Uuid) -> Result<FactType, Refusal>,
{
    /// The next copy number of the value `id`.
    ///
    /// # Errors
    /// `ValueSealFailed` when the copy count is past `u64`.
    fn next_copy(&mut self, id: &ValueId) -> Result<u64, Refusal> {
        let next = self.copies.entry(id.clone()).or_insert(0);
        let copy = *next;
        *next = copy.checked_add(1).ok_or(Refusal::ValueSealFailed)?;
        Ok(copy)
    }

    /// The plaintext of `value` sealed as the `copy`th copy of `id`.
    ///
    /// # Errors
    /// As `WrapKey::open_fact`.
    fn open(&mut self, id: &ValueId, copy: u64, value: &FactValue) -> Result<FactValue, Refusal> {
        let fact_type = (self.declared)(id.attribute())?;
        self.wrap.open_fact(id, copy, value, &fact_type)
    }

    /// The fact of `attribute` the act states of `holder`, opened when sensitive.
    ///
    /// # Errors
    /// As `open`.
    fn stated(&mut self, holder: &Changed, attribute: Uuid, value: &FactValue) -> Result<FactValue, Refusal> {
        if !self.sensitive.contains(&attribute) {
            return Ok(value.clone());
        }
        let id = holder.value_id(self.wall, self.tx, attribute);
        let copy = self.next_copy(&id)?;
        self.open(&id, copy, value)
    }

    /// The act fact of `attribute`, opened when sensitive.
    ///
    /// # Errors
    /// As `open`.
    fn act(&mut self, attribute: Uuid, value: &FactValue) -> Result<FactValue, Refusal> {
        if !self.sensitive.contains(&attribute) {
            return Ok(value.clone());
        }
        let id = ValueId::command_fact(self.wall, self.tx, attribute);
        let copy = self.next_copy(&id)?;
        self.open(&id, copy, value)
    }

    /// A personal call argument mapped by its owner attribute, or left as stored when no held kind owns it.
    ///
    /// # Errors
    /// As `open`.
    fn given(&mut self, owner: Option<Uuid>, value: &FactValue) -> Result<FactValue, Refusal> {
        let Some(attribute) = owner else {
            return Ok(value.clone());
        };
        let id = ValueId::command_fact(self.wall, self.tx, attribute);
        let copy = self.next_copy(&id)?;
        self.open(&id, copy, value)
    }

    /// `ask`, its value opened under `holder`.
    ///
    /// # Errors
    /// As `open`.
    fn fact_ask(&mut self, holder: &Changed, ask: &FactAsk) -> Result<FactAsk, Refusal> {
        let value = self.stated(holder, ask.attribute(), ask.value())?;
        Ok(FactAsk::new(ask.attribute(), value, ask.stance()))
    }

    /// `start`, its facts opened under the unit it starts.
    ///
    /// # Errors
    /// As `open`.
    fn starting(&mut self, start: &Starting) -> Result<Starting, Refusal> {
        let holder = Changed::Unit(start.unit());
        let mut facts = Vec::with_capacity(start.facts().len());
        for fact in start.facts() {
            facts.push(self.fact_ask(&holder, fact)?);
        }
        let mut out = start.clone();
        out.facts = facts;
        Ok(out)
    }

    /// `change`, its facts opened under the unit or node it changes.
    ///
    /// # Errors
    /// As `open`.
    fn changing(&mut self, change: &Changing) -> Result<Changing, Refusal> {
        let holder = change.changed();
        let mut facts = Vec::with_capacity(change.facts().len());
        for fact in change.facts() {
            facts.push(self.fact_ask(&holder, fact)?);
        }
        let mut out = change.clone();
        out.facts = facts;
        Ok(out)
    }

    /// `ask`, an act node fact opened when sensitive.
    ///
    /// # Errors
    /// As `open`.
    fn ask(&mut self, ask: &Ask) -> Result<Ask, Refusal> {
        match ask {
            Ask::Fact { attribute, value } => {
                let value = self.act(*attribute, value)?;
                Ok(Ask::Fact { attribute: *attribute, value })
            }
            Ask::Approval { attribute, decision } => Ok(Ask::Approval { attribute: *attribute, decision: decision.clone() }),
        }
    }

    /// The act node facts, each opened.
    ///
    /// # Errors
    /// As `open`.
    fn asks(&mut self, asks: &[Ask]) -> Result<Vec<Ask>, Refusal> {
        let mut out = Vec::with_capacity(asks.len());
        for ask in asks {
            out.push(self.ask(ask)?);
        }
        Ok(out)
    }

    /// The facts a trigger, an action or a transaction states, each opened.
    ///
    /// # Errors
    /// As `open`.
    fn act_facts(&mut self, facts: &ActFacts) -> Result<ActFacts, Refusal> {
        let mut out = ActFacts::Unstated;
        for fact in facts.stated() {
            let value = self.act(fact.attribute(), fact.value())?;
            out = out.with(ActFact::new(fact.attribute(), value));
        }
        Ok(out)
    }

    /// `node`, its facts opened under the node's own id.
    ///
    /// # Errors
    /// As `open`; `BeginningWithoutMember` for a stored node with no member.
    fn beginning(&mut self, node: &Beginning) -> Result<Beginning, Refusal> {
        let holder = Changed::Node(node.id());
        let mut facts = Vec::with_capacity(node.facts().len());
        for ask in node.facts() {
            match ask {
                Ask::Fact { attribute, value } => {
                    let value = self.stated(&holder, *attribute, value)?;
                    facts.push(Ask::Fact { attribute: *attribute, value });
                }
                Ask::Approval { attribute, decision } => facts.push(Ask::Approval { attribute: *attribute, decision: decision.clone() }),
            }
        }
        let members = node.members();
        let (first, others) = members.split_first().ok_or(Refusal::Node(node::refusal::Refusal::BeginningWithoutMember))?;
        Ok(Beginning::restored(node.wall(), node.tx(), node.ordinal(), first.clone(), others, facts, node.under().clone())?)
    }

    /// `asked`, its begun nodes' facts opened and its steps kept as stored.
    ///
    /// # Errors
    /// As `beginning`.
    fn links(&mut self, asked: &Asked) -> Result<Asked, Refusal> {
        let mut rebuilt = Asked::none();
        for (member, node, step) in asked.steps() {
            rebuilt = rebuilt.restored_step(member, node, step);
        }
        for node in asked.begun() {
            rebuilt = rebuilt.beginning(self.beginning(node)?);
        }
        Ok(rebuilt)
    }

    /// `calling`, its personal arguments opened by the attribute that owns each.
    ///
    /// # Errors
    /// As `open`.
    fn calling(&mut self, calling: &Realized<Naming>, kinds: &WallKinds) -> Result<Realized<Naming>, Refusal> {
        match calling {
            Realized::Generic => Ok(Realized::Generic),
            Realized::Kind(naming) => {
                let sensitive = self.sensitive;
                let opened = naming.opened(kinds, sensitive, |_source, owner, value| self.given(owner, value))?;
                Ok(Realized::Kind(opened))
            }
        }
    }
}

impl Command {
    /// This command with every personal value opened from its stored sealed copy, in the order the stored form wrote them, for the
    /// writer to plan it as it was first applied; the stored envelope stays on the returned command so its proof hash and its command
    /// row stay the stored ones. A command that was not decoded from a stored envelope is returned as it is.
    ///
    /// # Errors
    /// `ValueErased` when a value the command holds is a sealed value whose key was destroyed or never drawn; the key service's and
    /// declaration's refusals as `WrapKey::open_fact` and `Memory::fact_type` give them.
    pub(crate) fn opened<F>(&self, wrap: &WrapKey, marks: &Marks<'_>, declared: &F) -> Result<Self, Refusal>
    where
        F: Fn(Uuid) -> Result<FactType, Refusal>,
    {
        if self.stored().is_none() {
            return Ok(self.clone());
        }
        let mut opened = self.clone();
        let wall = wrap.wall();
        let tx = opened.content.transaction();
        let sensitive = marks.sensitive();
        let kinds = marks.kinds();
        let mut reader = Walk { wrap, declared, sensitive, wall, tx, copies: BTreeMap::new() };
        if matches!(opened.origination(), Origination::Written(_)) {
            let mut starts = Vec::with_capacity(opened.content.starts.len());
            for start in &opened.content.starts {
                starts.push(reader.starting(start)?);
            }
            opened.content.starts = starts;
            let mut changes = Vec::with_capacity(opened.content.changes.len());
            for change in &opened.content.changes {
                changes.push(reader.changing(change)?);
            }
            opened.content.changes = changes;
            let trigger_facts = reader.act_facts(&opened.trigger_facts)?;
            opened.trigger_facts = trigger_facts;
            let links = reader.links(&opened.content.links)?;
            opened.content.links = links;
            let action_facts = reader.act_facts(&opened.content.action_facts)?;
            opened.content.action_facts = action_facts;
            let transaction_facts = reader.act_facts(&opened.content.transaction_facts)?;
            opened.content.transaction_facts = transaction_facts;
            let calling = reader.calling(&opened.content.calling, kinds)?;
            opened.content.calling = calling;
        } else {
            let trigger_facts = reader.act_facts(&opened.trigger_facts)?;
            opened.trigger_facts = trigger_facts;
            let node_facts = reader.asks(&opened.node_facts)?;
            opened.node_facts = node_facts;
            let mut starts = Vec::with_capacity(opened.content.starts.len());
            for start in &opened.content.starts {
                starts.push(reader.starting(start)?);
            }
            opened.content.starts = starts;
            let mut changes = Vec::with_capacity(opened.content.changes.len());
            for change in &opened.content.changes {
                changes.push(reader.changing(change)?);
            }
            opened.content.changes = changes;
            let action_facts = reader.act_facts(&opened.content.action_facts)?;
            opened.content.action_facts = action_facts;
            let transaction_facts = reader.act_facts(&opened.content.transaction_facts)?;
            opened.content.transaction_facts = transaction_facts;
            let links = reader.links(&opened.content.links)?;
            opened.content.links = links;
            let calling = reader.calling(&opened.content.calling, kinds)?;
            opened.content.calling = calling;
        }
        Ok(opened)
    }
}
