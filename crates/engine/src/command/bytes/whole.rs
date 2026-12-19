//! The stored form of a command whole: its parts in their fixed order.

use crate::command::act_fact::ActFacts;
use crate::command::bytes::act_facts::put_act_facts;
use crate::command::bytes::asks::put_asks;
use crate::command::bytes::begun::Begun;
use crate::command::bytes::changed::ChangedCase;
use crate::command::bytes::fact_ask::put_fact_ask;
use crate::command::bytes::realized::RealizedCase;
use crate::command::bytes::slot::Slot;
use crate::command::bytes::trigger::Trigger;
use crate::command::changing::{Changed, Changing};
use crate::command::content::Content;
use crate::command::declare::Declare;
use crate::command::end::End;
use crate::command::erasing::Erasing;
use crate::command::fact_ask::FactAsk;
use crate::command::founds::Founds;
use crate::command::keying::Keying;
use crate::command::origination::Origination;
use crate::command::reading::Reading;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::command::whole::Command;
use crate::keys::Erasure;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use action::operation::Operation;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;
use node::change::Step;
use node::fact::Ask;
use node::member::Member;
use record::path::Move;
use record::start::{Pinned, Under};
use record::value::Sides;

impl Command {
    /// The bytes a command is stored as.
    ///
    /// # Errors
    /// The refusal of a part the command cannot state: its claim's signature (`Command::signed`) or a part's own.
    pub fn encode(&self) -> Result<Vec<u8>, Refusal> {
        self.encode_with(&mut |_attribute, value, put| {
            value.put(put);
            Ok(())
        })
    }

    /// The bytes a command is stored as, each fact value written by `sealer` so a personal value is sealed and every other is
    /// written whole.
    pub(super) fn encode_with<S>(&self, sealer: &mut S) -> Result<Vec<u8>, Refusal>
    where
        S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
    {
        let command = self;
        // Every field of the command and of its content is named with no rest pattern, so a part added to a command does not
        // compile until it is written here; the origination is read through its accessor (`Command::signed` needs the whole).
        let Command { origination: _read_through_its_accessor, trigger_facts, trigger_under, node_facts, content } = command;
        // `expanded` is made by the parse of a written body, which is stored as the body and never as these parts: it is read through
        // `Content::expansions` where a command is judged, and written nowhere.
        let Content {
            expanded: _derived_by_the_parse,
            transaction,
            reason,
            moves,
            starts,
            changes,
            declarations,
            endings,
            keyings,
            action_facts,
            transaction_facts,
            links,
            grants,
            founds,
            calling,
            transaction_under,
            reads,
            erasing,
        } = content;
        let mut put: Vec<u8> = Vec::new();
        put.number(command.origination().number());
        match command.origination() {
            Origination::Initiated(caused) => caused.put(&mut put),
            Origination::Signs(_signer) => command.signed()?.put(&mut put),
            Origination::Delivered(received) => received.put(&mut put),
            Origination::Written(written) => {
                // The body is the record: the claim, the body and the ids the parse issued are all that is stored. Only a command made by
                // the parse is encoded, so its ids are those the parse issued.
                written.received().put(&mut put);
                put.bytes(written.body());
                put.count(written.ids().len());
                for each in written.ids() {
                    put.id(*each);
                }
                return Ok(put);
            }
        }
        put_act_facts(trigger_facts, &mut put, sealer)?;
        put.number(trigger_under.number());
        match trigger_under {
            Realized::Generic => {}
            Realized::Kind(under) => under.pinned().put(&mut put),
        }
        put_asks(node_facts, &mut put, sealer)?;
        put.id(*transaction);
        put.text(reason);
        moves.put(&mut put);
        put.count(starts.len());
        for each in starts {
            put.id(each.unit());
            each.sides().put(&mut put);
            each.kind().put(&mut put);
            put.count(each.facts().len());
            for fact in each.facts() {
                put_fact_ask(Changed::Unit(each.unit()), fact, &mut put, sealer)?;
            }
            put.id(each.state_attribute());
        }
        put.count(changes.len());
        for each in changes {
            let changed = each.changed();
            put.number(changed.number());
            match changed {
                Changed::Unit(id) | Changed::Node(id) => put.id(id),
            }
            put.count(each.facts().len());
            for fact in each.facts() {
                put_fact_ask(changed.clone(), fact, &mut put, sealer)?;
            }
        }
        put.count(declarations.len());
        for each in declarations {
            each.put(&mut put);
        }
        put.count(endings.len());
        for each in endings {
            each.put(&mut put);
        }
        put.count(keyings.len());
        for each in keyings {
            each.put(&mut put);
        }
        put_act_facts(action_facts, &mut put, sealer)?;
        put_act_facts(transaction_facts, &mut put, sealer)?;
        let steps = links.steps();
        put.count(steps.len());
        for (member, node, step) in steps {
            member.put(&mut put);
            put.id(node);
            put.number(step.number());
        }
        put.count(links.begun().len());
        for node in links.begun() {
            Begun::put(node, grants, &mut put);
        }
        // What the act is to its wall, by its case (`Founds`).
        founds.put(&mut put);
        put.number(calling.number());
        match calling {
            Realized::Generic => {}
            Realized::Kind(naming) => {
                let (name, version, grant, arguments) = naming.parts();
                let units = naming.handed();
                put.text(name);
                put.number(version);
                put.number(grant.number());
                put.count(arguments.len());
                for (argument, stated) in arguments {
                    put.text(argument);
                    // A call's argument is personal when the kind binds it to a fact it marks sensitive (`Naming::personal`).
                    sealer(Slot::Argument(argument), stated, &mut put)?;
                }
                put.count(units.len());
                for (parameter, unit) in units {
                    put.text(parameter);
                    put.id(*unit);
                }
            }
        }
        put.count(reads.len());
        for each in reads {
            put.id(each.wall());
            put.id(each.unit());
            put.number(each.version());
        }
        put.number(transaction_under.number());
        match transaction_under {
            Realized::Generic => {}
            Realized::Kind(under) => under.pinned().put(&mut put),
        }
        // Last, and only for a command of contract 15 or later: a command stored before it ends here, as its bytes always did
        // (ADR 0012 step 2).
        match erasing {
            Erasing::Unlisted => {}
            Erasing::Listed(erasures) => {
                put.count(erasures.len());
                for each in erasures {
                    each.put(&mut put);
                }
            }
        }
        Ok(put)
    }

    /// The command the stored bytes are of.
    ///
    /// # Errors
    /// The codec's `BodyMalformed` (`base::codec`) for bytes cut short, left over, a flag that is neither 0 nor 1 or a text that is
    /// not UTF-8; `CaseUnknown` for a case no part has; the unit's own refusal of a part its own function refuses.
    ///
    /// A command signed over a body is no command until the writer parses its body, so its bytes are refused here with
    /// `BodyNeedsKinds`: they are read by `Sent::decode`, which gives the written command that has no content to ask.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        let mut take: &[u8] = bytes;
        match Trigger::take(&mut take)? {
            Trigger::Held(origination) => Self::decoded(origination, take),
            Trigger::Written(_unparsed) => Err(Fault::BodyNeedsKinds.into()),
        }
    }

    /// The command whose trigger was read from the front of its stored bytes and whose other parts are `take`.
    pub(super) fn decoded(origination: Origination, mut take: &[u8]) -> Result<Self, Refusal> {
        let trigger_facts = ActFacts::take(&mut take)?;
        let trigger_under = match RealizedCase::from_number(take.number()?)? {
            RealizedCase::Generic => Realized::Generic,
            RealizedCase::Kind => Realized::Kind(Pinned::take(&mut take)?),
        };
        let node_facts = Vec::<Ask>::take(&mut take)?;
        let transaction = take.id()?;
        let reason = take.text()?.to_owned();
        let moves = Vec::<Move>::take(&mut take)?;
        let mut starts = Vec::new();
        for _each in 0..take.count()? {
            let unit = take.id()?;
            let sides = Sides::take(&mut take)?;
            let kind = Under::take(&mut take)?;
            let facts = Vec::<FactAsk>::take(&mut take)?;
            let mut start = Starting::restored(unit, sides, kind, take.id()?);
            for fact in facts {
                start = start.stating(fact);
            }
            starts.push(start);
        }
        let mut changes = Vec::new();
        for _each in 0..take.count()? {
            let mut change = match ChangedCase::from_number(take.number()?)? {
                ChangedCase::Unit => Changing::new(take.id()?),
                ChangedCase::Node => Changing::node(take.id()?),
            };
            for fact in Vec::<FactAsk>::take(&mut take)? {
                change = change.stating(fact);
            }
            changes.push(change);
        }
        let mut declarations = Vec::new();
        for _each in 0..take.count()? {
            declarations.push(Declare::take(&mut take)?);
        }
        let mut endings = Vec::new();
        for _each in 0..take.count()? {
            endings.push(End::take(&mut take)?);
        }
        let mut keyings = Vec::new();
        for _each in 0..take.count()? {
            keyings.push(Keying::take(&mut take)?);
        }
        let action_facts = ActFacts::take(&mut take)?;
        let transaction_facts = ActFacts::take(&mut take)?;
        let mut steps = Vec::new();
        for _each in 0..take.count()? {
            steps.push((Member::take(&mut take)?, take.id()?, Step::from_number(take.number()?)?));
        }
        let mut begun = Vec::new();
        for _each in 0..take.count()? {
            begun.push(Begun::take(&mut take)?);
        }
        let founds = Founds::take(&mut take)?;
        let calling = match RealizedCase::from_number(take.number()?)? {
            RealizedCase::Generic => Realized::Generic,
            RealizedCase::Kind => {
                let (name, version, grant) = (take.text()?, take.number()?, Operation::from_number(take.number()?)?);
                let mut arguments = Vec::new();
                for _each in 0..take.count()? {
                    arguments.push((take.text()?, FactValue::take(&mut take)?));
                }
                let mut units = Vec::new();
                for _each in 0..take.count()? {
                    units.push((take.text()?, take.id()?));
                }
                Realized::Kind((name, version, grant, arguments, units))
            }
        };
        let mut readings = Vec::new();
        for _each in 0..take.count()? {
            readings.push(Reading::restored(take.id()?, take.id()?, take.number()?));
        }
        let transaction_under = match RealizedCase::from_number(take.number()?)? {
            RealizedCase::Generic => Realized::Generic,
            RealizedCase::Kind => Realized::Kind(Pinned::take(&mut take)?),
        };
        // A command stored before contract 15 ends at its transaction's kind: no list follows. One of contract 15 or later holds
        // its list, an empty one included (ADR 0012 step 2).
        let erasing = if take.is_empty() {
            Erasing::Unlisted
        } else {
            let mut erasures = Vec::new();
            for _each in 0..take.count()? {
                erasures.push(Erasure::take(&mut take)?);
            }
            Erasing::Listed(erasures)
        };
        take.end()?;
        let mut command = Command::restored(origination, transaction, node_facts, reason, moves)?;
        for fact in trigger_facts.into_acts() {
            command = command.trigger_stating(fact);
        }
        if let Realized::Kind(pinned) = trigger_under {
            command = command.trigger_under(pinned.name(), pinned.version())?;
        }
        for fact in action_facts.into_acts() {
            command = command.action_stating(fact);
        }
        for fact in transaction_facts.into_acts() {
            command = command.transaction_stating(fact);
        }
        for start in starts {
            command = command.starting(start);
        }
        for change in changes {
            command = command.changing(change);
        }
        for (member, node, step) in steps {
            command = command.restored_step(member, node, step);
        }
        for each in begun {
            command = match each {
                Begun::Plain(node) => command.beginning(node),
                Begun::Granting(node, operation, scope) => command.restored_granting(node, operation, scope),
            };
        }
        for reading in readings {
            command = command.restored_reading(reading);
        }
        command = command.restored_declaring(declarations, endings);
        for keying in keyings {
            command = match keying {
                Keying::Begin(public) => command.beginning_key(*public),
                Keying::End(key) => command.ending_key(key),
            };
        }
        if let Realized::Kind((name, version, grant, arguments, units)) = calling {
            let borrowed: Vec<(&str, FactValue)> = arguments.iter().map(|(argument, stated)| (*argument, stated.clone())).collect();
            command = command.calling_handing(name, version, grant, &borrowed, &units).map_err(crate::kind_rules::refusal::Rule::Unit)?;
        }
        if let Realized::Kind(pinned) = transaction_under {
            command = command.transaction_under(pinned.name(), pinned.version())?;
        }
        Ok(command.restored_founds(founds).restored_erasing(erasing))
    }
}
