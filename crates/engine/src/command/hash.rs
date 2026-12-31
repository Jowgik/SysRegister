//! The hash of a command, each of its parts as fields of it.

use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::changing::{Changed, Changing};
use crate::command::content::Content;
use crate::command::declare::Declare;
use crate::command::end::End;
use crate::command::erasing::Erasing;
use crate::command::fact_ask::FactAsk;
use crate::command::founds::Founds;
use crate::command::keying::Keying;
use crate::command::reading::Reading;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::command::whole::Command;
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;

impl FactAsk {
    /// The fact as fields of its command's hash: the attribute, the type's number, the value's bytes and whether it is asserted.
    fn fields(&self) -> [Field<'_>; 4] {
        let Self { attribute, value, stance } = self;
        [Field::Id(*attribute), Field::Int(value.fact_type().number()), Field::Bytes(value.encode().into()), stance.field()]
    }
}

impl ActFact {
    /// The fact as fields of its command's hash: the attribute, the type's number and the value's bytes.
    fn fields(&self) -> [Field<'_>; 3] {
        let Self { attribute, value } = self;
        [Field::Id(*attribute), Field::Int(value.fact_type().number()), Field::Bytes(value.encode().into())]
    }
}

impl ActFacts {
    /// The facts as fields of their command's hash: their count, then each fact in the order stated.
    fn fields(&self) -> Result<Vec<Field<'_>>, UnitRefusal> {
        let mut fields = vec![Field::count(self.stated().count())?];
        fields.extend(self.stated().flat_map(ActFact::fields));
        Ok(fields)
    }
}

impl Starting {
    /// The start as fields of its command's hash: its unit, its two sides, what it is realized under (the kind, its version and the
    /// unit's own mod of it, each part of the mod absent when it has none), the count of its facts and each fact.
    fn fields(&self) -> Result<Vec<Field<'_>>, UnitRefusal> {
        let Self { unit, sides, kind, state: _state, facts } = self;
        let (mod_class, mod_body) = match kind.modding() {
            record::start::Modding::Modded(modded) => (Field::Int(modded.class()), Field::Bytes(modded.body().into())),
            record::start::Modding::Unmodded => (Field::Absent, Field::Absent),
        };
        let mut fields = vec![
            Field::Id(*unit),
            sides.owe().field(),
            sides.hold().field(),
            Field::Text(kind.name().into()),
            Field::Int(kind.version()),
            mod_class,
            mod_body,
            Field::count(facts.len())?,
        ];
        fields.extend(facts.iter().flat_map(FactAsk::fields));
        Ok(fields)
    }
}

impl Changing {
    /// The change as fields of its command's hash: what it names (its case and id), the count of its facts and each fact.
    fn fields(&self) -> Result<Vec<Field<'_>>, UnitRefusal> {
        let Self { changed, facts } = self;
        let (Changed::Unit(id) | Changed::Node(id)) = changed;
        let mut fields = vec![Field::Int(changed.number()), Field::Id(*id), Field::count(facts.len())?];
        fields.extend(facts.iter().flat_map(FactAsk::fields));
        Ok(fields)
    }
}

impl Declare {
    /// The declaration as fields of its command's hash: the case's number, then what the case holds.
    fn fields(&self) -> Vec<Field<'_>> {
        match self {
            Self::Fact(declaration) => std::iter::once(Field::Int(self.number())).chain(declaration.fields()).collect(),
            Self::Measure(measure) => vec![Field::Int(self.number()), Field::Id(*measure)],
            Self::Kind(statement) => std::iter::once(Field::Int(self.number())).chain(statement.fields()).collect(),
        }
    }
}

impl End {
    /// The end as fields of its command's hash: the case's number, the transaction and the line of the declaration it names.
    fn fields(&self) -> [Field<'_>; 3] {
        let (Self::Fact(ending) | Self::Measure(ending)) = self;
        [Field::Int(self.number()), Field::Id(ending.tx()), Field::Int(ending.line())]
    }
}

impl Keying {
    /// The change as fields of its command's hash: the case's number, then what the case holds.
    fn fields(&self) -> Vec<Field<'_>> {
        match self {
            Self::Begin(public) => std::iter::once(Field::Int(self.number())).chain(public.fields()).collect(),
            Self::End(key) => vec![Field::Int(self.number()), Field::Id(*key)],
            Self::Named { public, meta } => std::iter::once(Field::Int(self.number())).chain(public.fields()).chain(meta.fields()).collect(),
        }
    }
}

impl Reading {
    /// The reading as fields of its command's hash: its wall, its unit and its version.
    fn fields(&self) -> [Field<'_>; 3] {
        let Self { wall, unit, version } = self;
        [Field::Id(*wall), Field::Id(*unit), Field::Int(*version)]
    }
}

impl Founds {
    /// The two fields of a command's hash: the case's number (`Founds::number`, the one numbering the stored command writes too), then
    /// its automation agent or its administration agent, or absent.
    const fn fields(&self) -> [Field<'static>; 2] {
        match self {
            Self::Not | Self::Wall => [Field::Int(self.number()), Field::Absent],
            Self::Automated(agent) | Self::Administers(agent) => [Field::Int(self.number()), Field::Id(*agent)],
        }
    }
}

impl Erasing {
    /// The list as fields of its command's hash: none for a content with no list, so its hash is the one it was signed with; the count
    /// and each erasure (its unit, its first fact, the count of the others and each) for a listed one.
    fn fields(&self) -> Result<Vec<Field<'static>>, UnitRefusal> {
        match self {
            Self::Unlisted => Ok(Vec::new()),
            Self::Listed(erasures) => {
                let mut fields = vec![Field::count(erasures.len())?];
                for each in erasures {
                    let named = each.first_and_rest();
                    fields.extend([Field::Id(each.unit()), Field::Id(named.first), Field::count(named.rest.len())?]);
                    fields.extend(named.rest.into_iter().map(Field::Id));
                }
                Ok(fields)
            }
        }
    }
}

impl Content {
    /// The content as fields of its command's hash, every field named with no rest pattern so a field added to the content does
    /// not compile until the hash holds it: the transaction, the reason, then each list with its count in the order asked.
    fn fields(&self) -> Result<Vec<Field<'_>>, UnitRefusal> {
        // `expanded` is the nodes `links` begins that a start's link made: they are in the hash as nodes begun, and the start's body is
        // what makes them, so the hash holds them once.
        let Self { expanded: _begun_among_the_links, transaction, reason, moves, starts, changes, declarations, endings, keyings, action_facts, transaction_facts, links, grants, founds, calling, reads, transaction_under, erasing } = self;
        let mut fields = vec![Field::Id(*transaction), Field::Text(reason.into()), Field::count(moves.len())?];
        for each in moves {
            fields.extend([Field::Id(each.measure()), Field::Int(each.amount()), Field::Id(each.from()), Field::Id(each.to())]);
        }
        fields.push(Field::count(starts.len())?);
        for each in starts {
            fields.extend(each.fields()?);
        }
        fields.push(Field::count(changes.len())?);
        for each in changes {
            fields.extend(each.fields()?);
        }
        fields.push(Field::count(declarations.len())?);
        fields.extend(declarations.iter().flat_map(Declare::fields));
        fields.push(Field::count(endings.len())?);
        fields.extend(endings.iter().flat_map(End::fields));
        fields.push(Field::count(keyings.len())?);
        fields.extend(keyings.iter().flat_map(Keying::fields));
        fields.extend(action_facts.fields()?);
        fields.extend(transaction_facts.fields()?);
        fields.extend(links.fields(|node| match self.grants(node) {
            Some(operation) => Field::Int(operation.number()),
            None => Field::Absent,
        })?);
        fields.push(Field::count(grants.len())?);
        for (node, (_operation, scope)) in grants {
            fields.extend([Field::Id(*node), Field::Bytes(scope.encode().into())]);
        }
        fields.extend(founds.fields());
        match calling {
            Realized::Kind(naming) => fields.extend(naming.fields()?),
            Realized::Generic => fields.push(Field::Absent),
        }
        fields.push(Field::count(reads.len())?);
        fields.extend(reads.iter().flat_map(Reading::fields));
        match transaction_under {
            Realized::Kind(under) => fields.extend(under.fields()),
            Realized::Generic => fields.push(Field::Absent),
        }
        // Last, and only for a content of contract 15 or later: a content signed before it hashes as it was signed (ADR 0012 step 2).
        fields.extend(erasing.fields()?);
        Ok(fields)
    }
}

/// The tag that names the encoding of a command's hash, so another encoding or another version can never be read as this one.
const COMMAND_TAG: &str = "jowgik.command.hash.1";

impl Command {
    /// The hash of the whole command, in one fixed encoding (docs/design.md, E1): the leaf of every field the command holds but
    /// its trigger's own, so a change of any one of them is a change of the hash. Every field is named, with no rest pattern.
    ///
    /// # Errors
    /// `FieldTooLong` when a text, bytes or a list is longer than a leaf holds.
    pub fn hash(&self) -> Result<[u8; 32], UnitRefusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.hash());
        }
        self.hash_of(&self.content)
    }

    /// The hash of this command over `content` in place of its own: its own for `hash`, and for `rehashed` its own as the first attempt
    /// of the ask would have named it.
    ///
    /// # Errors
    /// As `hash`.
    pub(super) fn hash_of(&self, content: &Content) -> Result<[u8; 32], UnitRefusal> {
        let Self { origination: _signed_over_the_hash, trigger_facts, trigger_under, node_facts, content: _given, stored: _read_by_hash } = self;
        let mut fields = vec![Field::Text(COMMAND_TAG.into())];
        fields.extend(trigger_facts.fields()?);
        match trigger_under {
            Realized::Kind(under) => fields.extend(under.fields()),
            Realized::Generic => fields.push(Field::Absent),
        }
        fields.push(Field::count(node_facts.len())?);
        for fact in node_facts {
            fields.extend(fact.fields());
        }
        fields.extend(content.fields()?);
        Domain::Command.leaf(&fields)
    }
}
