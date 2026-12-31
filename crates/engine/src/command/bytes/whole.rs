//! The stored form of a command whole: its parts in their fixed order.

use crate::command::act_fact::ActFacts;
use crate::command::bytes::act_facts::put_act_facts;
use crate::command::bytes::asks::put_asks;
use crate::command::bytes::begun::Begun;
use crate::command::bytes::called::{put_called, take_called};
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
use base::codec::{Caller, Part, Put, Take};
use base::fact::FactValue;
use node::change::Step;
use node::fact::Ask;
use node::member::Member;
use record::path::Move;
use record::start::{Pinned, Under};
use record::value::Sides;

/// Writes the units a command starts, each fact value by `sealer`, as `take_starts` reads them.
fn put_starts<S>(starts: &[Starting], put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.count(starts.len());
    for each in starts {
        put.id(each.unit());
        each.sides().put(put);
        each.kind().put(put);
        put.count(each.facts().len());
        for fact in each.facts() {
            put_fact_ask(Changed::Unit(each.unit()), fact, put, sealer)?;
        }
        put.id(each.state_attribute());
    }
    Ok(())
}

/// Writes the units and nodes a command changes, each fact value by `sealer`, as `take_changes` reads them.
fn put_changes<S>(changes: &[Changing], put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.count(changes.len());
    for each in changes {
        let holder = each.changed();
        put.number(holder.number());
        match holder {
            Changed::Unit(id) | Changed::Node(id) => put.id(id),
        }
        put.count(each.facts().len());
        for fact in each.facts() {
            put_fact_ask(holder.clone(), fact, put, sealer)?;
        }
    }
    Ok(())
}

/// The units a stored command starts, read from the front of `take`.
fn take_starts<'a, T: Take<'a>>(take: &mut T) -> Result<Vec<Starting>, Refusal> {
    let mut starts = Vec::new();
    for _each in 0..take.count()? {
        let unit = take.id()?;
        let sides = Sides::take(take)?;
        let kind = Under::take(take)?;
        let facts = Vec::<FactAsk>::take(take)?;
        let mut start = Starting::restored(unit, sides, kind, take.id()?);
        for fact in facts {
            start = start.stating(fact);
        }
        starts.push(start);
    }
    Ok(starts)
}

/// The units and nodes a stored command changes, read from the front of `take`.
fn take_changes<'a, T: Take<'a>>(take: &mut T) -> Result<Vec<Changing>, Refusal> {
    let mut changes = Vec::new();
    for _each in 0..take.count()? {
        let mut change = match ChangedCase::taken::<T>(take.number()?)? {
            ChangedCase::Unit => Changing::new(take.id()?),
            ChangedCase::Node => Changing::node(take.id()?),
        };
        for fact in Vec::<FactAsk>::take(take)? {
            change = change.stating(fact);
        }
        changes.push(change);
    }
    Ok(changes)
}

impl Command {
    /// The bytes a command is stored as.
    ///
    /// # Errors
    /// The refusal of a part the command cannot state: its claim's signature (`Command::signed`) or a part's own.
    pub fn encode(&self) -> Result<Vec<u8>, Refusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.bytes().to_vec());
        }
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
        let Command { origination: _read_through_its_accessor, trigger_facts, trigger_under, node_facts, content, stored: _read_through_stored } = command;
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
        put_starts(starts, &mut put, sealer)?;
        put_changes(changes, &mut put, sealer)?;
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
            Begun::put(node, grants, &mut put, sealer)?;
        }
        // What the act is to its wall, by its case (`Founds`).
        founds.put(&mut put);
        put_called(calling, &mut put, sealer)?;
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
        Self::decode_by::<&[u8]>(bytes)
    }

    /// The command the bytes a caller sent are of, read by the one reader of a stored command's.
    ///
    /// # Errors
    /// As `decode`, but every fault of the bytes themselves has the caller's own refusal, never the stored row's: `SentBodyMalformed`,
    /// `SentCaseUnknown`, `SentWidthWrong`, `SentBodyNeedsKinds` and the `Sent..` refusals of the units whose parts they are.
    pub fn decode_sent(bytes: &[u8]) -> Result<Self, Refusal> {
        Self::decode_by::<Caller<'_>>(bytes)
    }

    /// The command the bytes are of, whoever they are from: `T` is their source.
    fn decode_by<'a, T: Take<'a>>(bytes: &'a [u8]) -> Result<Self, Refusal> {
        if let Some((stored, inner)) = super::envelope::unwrap::<T>(bytes)? {
            return Ok(Self::decode_by::<T>(inner)?.with_stored(stored));
        }
        let mut take = T::over(bytes);
        match Trigger::take(&mut take)? {
            Trigger::Held(origination) => Self::decoded(origination, take),
            Trigger::Written(_unparsed) => Err(T::named(Fault::BodyNeedsKinds, Fault::SentBodyNeedsKinds).into()),
        }
    }

    /// The command whose trigger was read from the front of its bytes and whose other parts are `take`.
    pub(super) fn decoded<'a, T: Take<'a>>(origination: Origination, mut take: T) -> Result<Self, Refusal> {
        let trigger_facts = ActFacts::take(&mut take)?;
        let trigger_under = match RealizedCase::taken::<T>(take.number()?)? {
            RealizedCase::Generic => Realized::Generic,
            RealizedCase::Kind => Realized::Kind(Pinned::take(&mut take)?),
        };
        let node_facts = Vec::<Ask>::take(&mut take)?;
        let transaction = take.id()?;
        let reason = take.text()?.to_owned();
        let moves = Vec::<Move>::take(&mut take)?;
        let starts = take_starts(&mut take)?;
        let changes = take_changes(&mut take)?;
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
            steps.push((Member::take(&mut take)?, take.id()?, Step::taken::<T>(take.number()?)?));
        }
        let mut begun = Vec::new();
        for _each in 0..take.count()? {
            begun.push(Begun::take(&mut take)?);
        }
        let founds = Founds::take(&mut take)?;
        let calling = take_called(&mut take)?;
        let mut readings = Vec::new();
        for _each in 0..take.count()? {
            readings.push(Reading::restored(take.id()?, take.id()?, take.number()?));
        }
        let transaction_under = match RealizedCase::taken::<T>(take.number()?)? {
            RealizedCase::Generic => Realized::Generic,
            RealizedCase::Kind => Realized::Kind(Pinned::take(&mut take)?),
        };
        // A command stored before contract 15 ends at its transaction's kind: no list follows. One of contract 15 or later holds
        // its list, an empty one included (ADR 0012 step 2).
        let erasing = if take.ended() {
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
                Keying::Named { public, meta } => command.beginning_key_named(*public, *meta),
            };
        }
        if let Realized::Kind(naming) = calling {
            command = command.calling_naming(naming);
        }
        if let Realized::Kind(pinned) = transaction_under {
            command = command.transaction_under(pinned.name(), pinned.version())?;
        }
        Ok(command.restored_founds(founds).restored_erasing(erasing))
    }
}
