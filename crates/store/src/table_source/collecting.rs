//! Collects the marker lines of the source.

use crate::table_source::marker::{Kind, Marker};
use crate::table_source::refused::Refused;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

/// The prefix of a table marker line: a table's row type carries it, fully qualified so no module imports it.
const PREFIX: &str = "crate::schema!(";
/// The prefix of a create-step marker line whose table is not a `Table` of `table.rs`.
const STEP_PREFIX: &str = "crate::step!(";

/// Every marker under `dir`, in order of path and of line.
pub(super) fn markers(dir: &Path) -> Result<Vec<Marker>, Refused> {
    let mut found = Vec::new();
    collect(dir, &mut found)?;
    Ok(found)
}

/// Every source file under `dir`, in order of path, read for markers.
fn collect(dir: &Path, found: &mut Vec<Marker>) -> Result<(), Refused> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).map_err(|why| Refused::File(dir.to_owned(), why))? {
        paths.push(entry.map_err(|why| Refused::File(dir.to_owned(), why))?.path());
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(&path, found)?;
            continue;
        }
        if path.extension().and_then(OsStr::to_str) != Some("rs") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|why| Refused::File(path.clone(), why))?;
        for line in text.lines() {
            let trimmed = line.trim_start();
            if let Some(inside) = table_marker(trimmed) {
                found.push(Marker { path: path.clone(), kind: Kind::Table, inside: inside.to_owned() });
            } else if let Some(inside) = step_marker(trimmed) {
                found.push(Marker { path: path.clone(), kind: Kind::Step, inside: inside.to_owned() });
            }
        }
    }
    Ok(())
}

/// What is between `crate::schema!(` and `);` on one line, or None.
fn table_marker(line: &str) -> Option<&str> {
    line.strip_prefix(PREFIX)?.strip_suffix(");")
}

/// What is between `crate::step!(` and `);` on one line, or None.
fn step_marker(line: &str) -> Option<&str> {
    line.strip_prefix(STEP_PREFIX)?.strip_suffix(");")
}
