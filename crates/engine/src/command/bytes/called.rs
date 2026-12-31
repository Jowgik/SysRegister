//! The stored form of the call a command makes.

use crate::command::bytes::slot::Slot;
use crate::command::realized::Realized;
use crate::grant::Naming;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use action::operation::Operation;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::{Arguments, Item, Source};

/// Whether a stored command calls an operation kind, and whether the call gives a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalledCase {
    /// The command calls no kind.
    Nothing,
    /// The command calls a kind and gives it no list.
    Kind,
    /// The command calls a kind and gives it lists, which follow its units (ADR 0018).
    Listing,
}

// 1 and 2 are the numbers every command stored before ADR 0018 holds here, so its bytes stand as they are.
base::numbered!(CalledCase, number, Fault::CaseUnknown | SentCaseUnknown, Nothing = 1, Kind = 2, Listing = 3);

/// The values given by name, each written by `sealer` at the place `at` says the call gives it.
fn put_facts<'a, S>(facts: &'a [(String, FactValue)], at: impl Fn(&'a str) -> Source<'a>, put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.count(facts.len());
    for (name, stated) in facts {
        put.text(name);
        // A call's value is personal when the kind binds it to a fact it marks sensitive (`Naming::personal`).
        sealer(Slot::Given(at(name)), stated, put)?;
    }
    Ok(())
}

/// The units given by name.
fn put_units(units: &[(String, Uuid)], put: &mut Vec<u8>) {
    put.count(units.len());
    for (name, unit) in units {
        put.text(name);
        put.id(*unit);
    }
}

/// The values given by name read back, as `put_facts` wrote them.
fn take_facts<'a, T: Take<'a>>(take: &mut T) -> Result<Vec<(&'a str, FactValue)>, Refusal> {
    let mut facts = Vec::new();
    for _each in 0..take.count()? {
        facts.push((take.text()?, FactValue::take(take)?));
    }
    Ok(facts)
}

/// The units given by name read back, as `put_units` wrote them.
fn take_units<'a, T: Take<'a>>(take: &mut T) -> Result<Vec<(&'a str, Uuid)>, Refusal> {
    let mut units = Vec::new();
    for _each in 0..take.count()? {
        units.push((take.text()?, take.id()?));
    }
    Ok(units)
}

/// The call `calling` written, or that there is none, each value written by `sealer`.
///
/// # Errors
/// The refusal of `sealer`.
pub(super) fn put_called<S>(calling: &Realized<Naming>, put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    let naming = match calling {
        Realized::Generic => {
            put.number(CalledCase::Nothing.number());
            return Ok(());
        }
        Realized::Kind(naming) => naming,
    };
    let lists = naming.lists();
    let case = if lists.is_empty() { CalledCase::Kind } else { CalledCase::Listing };
    put.number(case.number());
    let (name, version, grant, arguments) = naming.parts();
    put.text(name);
    put.number(version);
    put.number(grant.number());
    put_facts(arguments, Source::Argument, put, sealer)?;
    put_units(naming.handed(), put);
    match case {
        CalledCase::Nothing | CalledCase::Kind => {}
        CalledCase::Listing => {
            put.count(lists.len());
            for (list, items) in lists {
                put.text(list);
                put.count(items.len());
                for item in items {
                    put_facts(item.facts(), |field| Source::Field { list, field }, put, sealer)?;
                    put_units(item.units(), put);
                }
            }
        }
    }
    Ok(())
}

/// The call read back, as `put_called` wrote it.
///
/// # Errors
/// The source's refusal of a case no call has, `CaseUnknown` or `SentCaseUnknown`; the codec's refusal of a malformed body; the refusal of
/// a grant, a value, an id or the kind's pin.
pub(super) fn take_called<'a, T: Take<'a>>(take: &mut T) -> Result<Realized<Naming>, Refusal> {
    let case = CalledCase::taken::<T>(take.number()?)?;
    if case == CalledCase::Nothing {
        return Ok(Realized::Generic);
    }
    let (name, version, grant) = (take.text()?, take.number()?, Operation::taken::<T>(take.number()?)?);
    let facts = take_facts(take)?;
    let mut arguments = Arguments::of(&facts, &take_units(take)?);
    match case {
        CalledCase::Nothing | CalledCase::Kind => {}
        CalledCase::Listing => {
            for _list in 0..take.count()? {
                let list = take.text()?;
                let mut items = Vec::new();
                for _item in 0..take.count()? {
                    let facts = take_facts(take)?;
                    items.push(Item::of(&facts, &take_units(take)?));
                }
                arguments = arguments.listing(list, items);
            }
        }
    }
    let kind = unit::Pinned::of(name, version).map_err(|refused| crate::kind_rules::refusal::Rule::Unit(refused.into()))?;
    Ok(Realized::Kind(Naming::giving(kind, grant, arguments)))
}
