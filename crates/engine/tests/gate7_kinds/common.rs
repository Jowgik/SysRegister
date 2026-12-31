//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use engine::kind_rules::carried::Carried;
use engine::writer::Writer;
use base::id::Uuid;
use support::failure::Failure;
pub(crate) use fixture::image::{triggers};
pub(crate) use fixture::lane::{recorded, rows, trigger_of};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run};
pub(crate) use fixture::world::{AGENT};
pub(crate) use fixture::image::{Image, image};
pub(crate) use fixture::world::World;
pub(crate) use fixture::lane::Lane;
pub(crate) use fixture::lane::lane;
pub(crate) use fixture::sealed::{Sealed};


/// The declarations of the wall of `writer` that stand, read from its stored rows: what `Carried::read` holds a stored act's kind version to.
pub(crate) async fn standing_terms(lane: &Lane, writer: &Writer) -> Result<engine::declaration::Terms, Failure> {
    let declared: Vec<engine::declaration::fact::FactDeclarationRow<base::mark::Read>> = rows(&lane.walls, writer, store::declaration::fact::FactDeclarationColumn::Table).await?;
    let ends: Vec<engine::declaration::fact::FactEndRow<base::mark::Read>> = rows(&lane.walls, writer, store::declaration::end::Ends::Fact).await?;
    Ok(engine::declaration::Terms::of(writer.wall(), declared, &ends.into_iter().map(|end| (engine::declaration::end::Ended::ends(&end), end)).collect(), Vec::new(), &std::collections::BTreeMap::new())?)
}

/// The kind version the facts of one sealed act state, read as the writer reads an action's facts: held to the declarations in `standing`.
pub(crate) fn carried_from(held: &std::collections::BTreeMap<Uuid, base::fact::FactValue>, standing: &engine::declaration::Terms) -> Result<Carried, Failure> {
    let stated = fixture::shared::act_facts(held.iter().filter(|(attribute, _value)| Carried::owns(**attribute)).map(|(attribute, value)| (*attribute, value)))?;
    match Carried::read(&stated, &[], |_asked| Ok(standing.clone()))? {
        Some(carried) => Ok(carried),
        None => Err(Failure::missing("kind version stated by the act", &stated)),
    }
}
