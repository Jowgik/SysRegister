// Reads the workspace's Cargo.toml, the one home of the edition and the ban list (ADR 0002). Only flat `key = "value"`
// lines of a named table are read; that is all the edition and the lint tables hold.
use crate::refusal::Refusal;
use std::fs;

pub(crate) const ROOT: &str = "Cargo.toml";
pub(crate) const WORKSPACE: &str = "[workspace]";
pub(crate) const PACKAGE: &str = "[workspace.package]";
pub(crate) const RUST_LINTS: &str = "[workspace.lints.rust]";
pub(crate) const CLIPPY_LINTS: &str = "[workspace.lints.clippy]";
pub(crate) const DEPENDENCIES: &str = "[workspace.dependencies]";
pub(crate) const CLIPPY_CONF: &str = "clippy.toml";

pub(crate) fn read(path: &str) -> Result<String, Refusal> {
    fs::read_to_string(path).map_err(|e| Refusal::io(path, &e))
}

pub(crate) fn section(text: &str, header: &str) -> Option<Vec<(String, String)>> {
    let mut found: Option<Vec<(String, String)>> = None;
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == header;
            if inside && found.is_none() {
                found = Some(Vec::new());
            }
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let (Some(pairs), Some((key, value))) = (found.as_mut(), line.split_once(" = ")) {
            pairs.push((key.trim().to_owned(), value.trim().trim_matches('"').to_owned()));
        }
    }
    found
}

// The strings of one line of an array, up to its closing bracket: true when the bracket was on this line, None when a
// string is left open. A `#` outside a string starts a comment.
fn scan_items(line: &str, items: &mut Vec<String>) -> Option<bool> {
    let mut quote: Option<char> = None;
    let mut item = String::new();
    for c in line.chars() {
        if let Some(open) = quote {
            if c == open {
                items.push(std::mem::take(&mut item));
                quote = None;
            } else {
                item.push(c);
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if c == '#' {
            return Some(false);
        } else if c == ']' {
            return Some(true);
        }
    }
    if quote.is_some() { None } else { Some(false) }
}

// The strings of an array under `[workspace]` (`members`, `exclude`), on one line or over many; None when the key is
// absent. The workspace's own list, so a member added to it is read with no other edit.
pub(crate) fn workspace_list(text: &str, key: &str) -> Result<Option<Vec<String>>, Refusal> {
    let unreadable = || Refusal::ListUnreadable { manifest: ROOT.to_owned(), key: key.to_owned() };
    let mut inside = false;
    let mut items: Option<Vec<String>> = None;
    for raw in text.lines() {
        let line = raw.trim();
        let first = match items.as_mut() {
            Some(_) => line,
            None => {
                if line.starts_with('[') {
                    inside = line == WORKSPACE;
                    continue;
                }
                let opened = line
                    .strip_prefix(key)
                    .map(str::trim_start)
                    .and_then(|rest| rest.strip_prefix('='))
                    .map(str::trim_start)
                    .and_then(|rest| rest.strip_prefix('['));
                match (inside, opened) {
                    (true, Some(rest)) => {
                        items = Some(Vec::new());
                        rest
                    }
                    (true, None) | (false, Some(_) | None) => continue,
                }
            }
        };
        let Some(found) = items.as_mut() else {
            return Err(unreadable());
        };
        if scan_items(first, found).ok_or_else(unreadable)? {
            return Ok(items);
        }
    }
    if items.is_some() { Err(unreadable()) } else { Ok(None) }
}

pub(crate) fn table(text: &str, header: &str) -> Result<Vec<(String, String)>, Refusal> {
    section(text, header).ok_or_else(|| Refusal::LintTableMissing { section: header.to_owned() })
}

pub(crate) fn edition(text: &str) -> Result<String, Refusal> {
    let package = table(text, PACKAGE)?;
    package
        .into_iter()
        .find(|(key, _)| key == "edition")
        .map(|(_, value)| value)
        .ok_or_else(|| Refusal::LintTableMissing { section: format!("{PACKAGE} edition") })
}
