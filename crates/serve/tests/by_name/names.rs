//! The naming of facts (step 2): one name in one project is one attribute id, the same on every call, and a name the project does not
//! declare is refused, never guessed.

use crate::definitions::{Kind, compiled, file};
use base::id;
use contract::definitions::Fault;
use contract::names::Names;
use std::collections::BTreeSet;
use support::failure::Failure;

/// One name in one project is one id, every call; another name or another project is another id; the id is an id the engine takes
/// (version 7).
#[test]
fn correct_a_name_is_one_id_in_one_project() -> Result<(), Failure> {
    let project = id::issue();
    let names = Names::of(project);
    let first = names.attribute("price")?;
    let again = Names::of(project).attribute("price")?;
    let other_name = names.attribute("stock")?;
    let other_project = Names::of(id::issue()).attribute("price")?;
    if first != again || first == other_name || first == other_project {
        return Err(Failure::unequal("the id of price again, and not that of stock nor of price in another project", &first, &(again, other_name, other_project)));
    }
    let held = id::from_bytes(*first.as_bytes())?;
    if held == first { Ok(()) } else { Err(Failure::unequal("the attribute read back", &first, &held)) }
}

/// A name the project's declarations hold resolves to its id; a name they do not hold is `FactNameUnknown`, and a name that is no fact
/// name is `FactNameMalformed`.
#[test]
fn correct_an_unknown_name_is_refused_never_guessed() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let made = compiled(&file(&[Kind::note("Note")]), &names)?;
    let standing: BTreeSet<_> = made.declarations().iter().map(engine::declaration::fact::FactDeclaration::attribute).collect();
    let title = names.resolve("title", &standing)?;
    let declared = made.declarations().get(1).map(engine::declaration::fact::FactDeclaration::attribute);
    if Some(title) != declared {
        return Err(Failure::unequal("the id title resolves to", &declared, &Some(title)));
    }
    match names.resolve("subtitle", &standing) {
        Err(refused) if refused.fault() == Fault::FactNameUnknown => {}
        other => return Err(Failure::unequal("the fault of a name never declared", &Fault::FactNameUnknown, &other)),
    }
    match names.resolve("Title", &standing) {
        Err(refused) if refused.fault() == Fault::FactNameMalformed => Ok(()),
        other => Err(Failure::unequal("the fault of a name that is no fact name", &Fault::FactNameMalformed, &other)),
    }
}

/// A later version of the file that adds a fact keeps the ids of the facts it had, and the new fact has an id of its own.
#[test]
fn correct_a_later_version_reuses_the_id_of_a_name() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let one = compiled(&file(&[Kind::note("Note")]), &names)?;
    let mut grown = Kind::note("Note");
    grown.facts.push(crate::definitions::fact("subtitle", false, false, &crate::definitions::text_limits(&serde_json::json!("any"))));
    let two = compiled(&file(&[grown]), &names)?;
    let (before, after): (Vec<_>, Vec<_>) = (one.declarations().iter().map(engine::declaration::fact::FactDeclaration::attribute).collect(), two.declarations().iter().map(engine::declaration::fact::FactDeclaration::attribute).collect());
    if after.get(..before.len()) != Some(before.as_slice()) || after.len() != before.len().checked_add(1).ok_or_else(|| Failure::overflow("the count of facts"))? {
        return Err(Failure::unequal("the ids after the change, the earlier ones kept and one added", &before, &after));
    }
    Ok(())
}
