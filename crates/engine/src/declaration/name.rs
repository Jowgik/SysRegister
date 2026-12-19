//! The names a declaring act states for its facts (ADR 0005 section 5; founder, 2026-11-27: the portal's Table Editor must show a column
//! by the developer's own name and its type, never a raw attribute id). The name travels with the declaration in the act that declares
//! it: a `FactDeclaration` made `named` is written into the stored command under its own case number (`Declare::Fact` with a name is
//! case 4), so the sealed act and the command row the seal covers carry it, the command's hash covers it, and a replay declares it
//! again. No table and no column of the record is changed: the declaration's row is as it was and holds no name, and a declaration made
//! before this case read back has none, which a read says as none. The engine holds the name as the text it is told; what a developer
//! may call a fact is the front's rule (`contract::names`).

use crate::command::{Command, Declare};
use base::id::Uuid;

/// The names a command states for the attributes it declares, each attribute with its name: a declaration stated without a name has
/// none here. A fact is declared once by one act, so an attribute is at most once in one command.
#[must_use]
pub fn stated(command: &Command) -> Vec<(Uuid, &str)> {
    command
        .content()
        .declarations()
        .iter()
        .filter_map(|declared| match declared {
            Declare::Fact(fact) => fact.name().map(|name| (fact.attribute(), name)),
            Declare::Measure(_) | Declare::Kind(_) => None,
        })
        .collect()
}
