//! Writes the create-step block from the markers.

use crate::table_source::collecting::markers;
use crate::table_source::escaping::escaped;
use crate::table_source::marker::Kind;
use crate::table_source::parsing::{parse, parse_create};
use crate::table_source::refused::Refused;
use std::collections::BTreeMap;
use std::path::Path;

/// The create-step block the markers make: every create step once, in ascending order of its number, each as a `steps!` line.
///
/// # Errors
/// A create step that is not `Case = number, Kept, Compat, "description", builder`; two create steps sharing a number; no
/// create step at all; a source file that cannot be read.
pub fn render_steps() -> Result<String, Refused> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut by_number: BTreeMap<i64, String> = BTreeMap::new();
    for marker in markers(&root)? {
        let create = match marker.kind {
            Kind::Table => parse(&marker.inside, &marker.path)?.1.create,
            Kind::Step => Some(parse_create(&marker.inside, &marker.path, &marker.inside)?),
        };
        let Some(create) = create else {
            continue;
        };
        if let Some(first) = by_number.get(&create.number) {
            return Err(Refused::StepNumberTwice { number: create.number, first: first.clone(), second: create.case });
        }
        let line = format!(
            "{} = {}, {}, {}, \"{}\", {}",
            create.case,
            create.number,
            create.kept,
            create.compat,
            escaped(&create.description),
            create.builder
        );
        let _held = by_number.insert(create.number, line);
    }
    if by_number.is_empty() {
        return Err(Refused::NoStep(root));
    }
    let mut out = String::new();
    for line in by_number.values() {
        out.push_str("    ");
        out.push_str(line);
        out.push_str(";\n");
    }
    Ok(out)
}
