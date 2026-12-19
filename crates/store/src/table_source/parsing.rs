//! Parses what a marker states.

use crate::table_source::create::Create;
use crate::table_source::table::Table;
use std::path::Path;

/// The name and the table a marker's inside states, with its create step when the marker gives one.
pub(super) fn parse(inside: &str, path: &Path) -> Result<(String, Table), String> {
    let (table, create) = match inside.split_once("; step ") {
        Some((table, create)) => (table, Some(create)),
        None => (inside, None),
    };
    let mut parts = table.split("=>");
    let left = parts.next().ok_or_else(|| malformed(path, inside))?;
    let name = parts.next().ok_or_else(|| malformed(path, inside))?;
    let doc = parts.next().ok_or_else(|| malformed(path, inside))?;
    if parts.next().is_some() {
        return Err(malformed(path, inside));
    }
    let (ident, number) = left.split_once('=').ok_or_else(|| malformed(path, inside))?;
    let number = number.trim().parse::<i64>().map_err(|_not_a_number| malformed(path, inside))?;
    let name = unquote(name, path, inside)?;
    let doc = unquote(doc, path, inside)?;
    let ident = ident.trim();
    if ident.is_empty() || name.is_empty() || doc.is_empty() {
        return Err(malformed(path, inside));
    }
    let create = match create {
        Some(create) => Some(parse_create(create, path, inside)?),
        None => None,
    };
    Ok((name, Table { ident: ident.to_owned(), number, doc, create }))
}

/// The create step a marker states: `Case = number, Kept, Compat, "description", builder`.
pub(super) fn parse_create(part: &str, path: &Path, inside: &str) -> Result<Create, String> {
    let mut fields = part.splitn(5, ',');
    let head = fields.next().ok_or_else(|| malformed_step(path, inside))?;
    let kept = fields.next().ok_or_else(|| malformed_step(path, inside))?.trim();
    let compat = fields.next().ok_or_else(|| malformed_step(path, inside))?.trim();
    let description = fields.next().ok_or_else(|| malformed_step(path, inside))?;
    let builder = fields.next().ok_or_else(|| malformed_step(path, inside))?.trim();
    let (case, number) = head.split_once('=').ok_or_else(|| malformed_step(path, inside))?;
    let case = case.trim();
    let number = number.trim().parse::<i64>().map_err(|_not_a_number| malformed_step(path, inside))?;
    let description = unquote(description, path, inside)?;
    if case.is_empty() || description.is_empty() || builder.is_empty() {
        return Err(malformed_step(path, inside));
    }
    if kept != "Record" && kept != "Outside" && kept != "Listed" {
        return Err(malformed_step(path, inside));
    }
    if compat != "Compatible" && compat != "Breaking" {
        return Err(malformed_step(path, inside));
    }
    Ok(Create { case: case.to_owned(), number, kept: kept.to_owned(), compat: compat.to_owned(), description, builder: builder.to_owned() })
}

fn unquote(text: &str, path: &Path, inside: &str) -> Result<String, String> {
    let quoted = text.trim().strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).ok_or_else(|| malformed(path, inside))?;
    Ok(quoted.to_owned())
}

fn malformed(path: &Path, inside: &str) -> String {
    format!(
        "{}: a table marker is not 'Ident = number => \"name\" => \"doc\"' with an optional '; step Case = number, Kept, Compat, \"description\", builder': {inside}",
        path.display()
    )
}

fn malformed_step(path: &Path, inside: &str) -> String {
    format!("{}: a create step is not 'Case = number, Kept, Compat, \"description\", builder': {inside}", path.display())
}
