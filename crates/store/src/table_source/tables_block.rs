//! Writes the `tables!` block from the markers.

use crate::table_source::collecting::markers;
use crate::table_source::escaping::escaped;
use crate::table_source::marker::Kind;
use crate::table_source::parsing::parse;
use crate::table_source::refused::Refused;
use crate::table_source::table::Table;
use std::collections::BTreeMap;
use std::path::Path;

/// The `tables!` block the markers make: every table once, in ascending order of name, each with its number and its doc.
///
/// # Errors
/// A marker line that is not `crate::schema!(Ident = number => "name" => "doc"[, step ...]);`; two markers sharing a name, a
/// number or an ident; no marker at all; a source file that cannot be read.
pub fn render() -> Result<String, Refused> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut by_name: BTreeMap<String, Table> = BTreeMap::new();
    let mut numbers: BTreeMap<i64, String> = BTreeMap::new();
    let mut idents: BTreeMap<String, String> = BTreeMap::new();
    for marker in markers(&root)? {
        if marker.kind != Kind::Table {
            continue;
        }
        let (name, table) = parse(&marker.inside, &marker.path)?;
        if let Some(first) = by_name.get(&name) {
            return Err(Refused::NameTwice { first: first.ident.clone(), second: table.ident, name });
        }
        if let Some(first) = numbers.get(&table.number) {
            return Err(Refused::NumberTwice { number: table.number, first: first.clone(), second: table.ident });
        }
        if let Some(first) = idents.get(&table.ident) {
            return Err(Refused::IdentTwice { first: first.clone(), second: name, ident: table.ident });
        }
        let _named = idents.insert(table.ident.clone(), name.clone());
        let _numbered = numbers.insert(table.number, table.ident.clone());
        let _held = by_name.insert(name, table);
    }
    if by_name.is_empty() {
        return Err(Refused::NoTable(root));
    }
    let mut out = String::from("tables! {\n");
    for (name, table) in &by_name {
        out.extend(["    #[doc = \"", &escaped(&table.doc), "\"]\n    ", &table.ident, " = ", &table.number.to_string(), " => \"", name, "\",\n"]);
    }
    out.push_str("}\n");
    Ok(out)
}
