//! The layer check (AGENTS.md: "The levels are atom, unit, block, module"; his words, founder-rulings.md, 2026-11-13: "you use
//! atoms to build kinds, kinds to block and block to module"): a crate may depend only on a crate at its own level or below.
//!
//! The levels, one line each:
//!   base 0: depends on no crate of this workspace;
//!   atoms 1 (operators, record, trigger, node, transaction, action): on base and on each other;
//!   unit 2: on the atoms and base; store 2: on the atoms and base;
//!   seal 3 and sealer 3: on store, the atoms and base;
//!   engine 4: on unit, store, seal and the atoms;
//!   contract 5: on the engine and below, the wire contract every caller compiles against;
//!   serve 5: on contract, the engine and below, the front's HTTP server; front 5: on serve, the front's two binaries; portal 5: on
//!   contract, serve and below;
//!   cli 6: on all of them.
//!   control 6: on contract and serve and below (the control plane above the front, design.md section 8).
//! A crate under `crates/` that this table does not name is refused, so a new crate cannot slip in unplaced.

#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use support::failure::Failure;

/// The level of each crate of the workspace, the one home of the ordering.
const LEVELS: &[(&str, i32)] = &[
    ("base", 0),
    ("operators", 1),
    ("record", 1),
    ("trigger", 1),
    ("node", 1),
    ("transaction", 1),
    ("action", 1),
    ("unit", 2),
    ("store", 2),
    ("seal", 3),
    ("sealer", 3),
    ("engine", 4),
    ("contract", 5),
    ("serve", 5),
    ("front", 5),
    ("portal", 5),
    ("gateway", 5),
    ("cli", 6),
    ("control", 6),
    ("plane", 7),
];

/// The `[dependencies]` table of one Cargo.toml, as its keys: a flat key `name = ...` or one of a `name.workspace` form.
fn dependencies(manifest: &str, text: &str) -> Result<Vec<String>, Failure> {
    let mut inside = false;
    let mut names = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            inside = line == "[dependencies]";
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let key = line.split_once('=').map(|(key, _value)| key.trim()).ok_or_else(|| Failure::missing("`=` in a line of the manifest's dependencies", line).within(manifest))?;
        let name = match key.split_once('.') {
            Some((name, _field)) => name,
            None => key,
        };
        names.push(name.to_owned());
    }
    Ok(names)
}

#[cfg(test)]
fn check() -> Result<(), Failure> {
    let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates"));
    let levels: BTreeMap<&str, i32> = LEVELS.iter().copied().collect();
    let mut refused = Vec::new();
    let mut seen = Vec::new();
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir).map_err(|why| Failure::file(dir, why))? {
        entries.push(entry.map_err(|why| Failure::file(dir, why))?.path());
    }
    entries.sort();
    for path in entries {
        let manifest = path.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let shown = manifest.display().to_string();
        let text = fs::read_to_string(&manifest).map_err(|why| Failure::file(&manifest, why))?;
        let name = path.file_name().and_then(|name| name.to_str()).ok_or_else(|| Failure::missing("crate name in the path of a manifest", &manifest))?.to_owned();
        let rank = *levels.get(name.as_str()).ok_or_else(|| Failure::missing("level in the table for this crate under crates/", &name))?;
        seen.push(name.clone());
        for dependency in dependencies(&shown, &text)? {
            let Some(lower) = levels.get(dependency.as_str()) else {
                continue;
            };
            if *lower > rank {
                refused.push(format!("{name} (level {rank}) depends on {dependency} (level {lower})"));
            }
        }
    }
    for (name, _level) in LEVELS {
        if !seen.iter().any(|held| held == name) {
            refused.push(format!("{name}: named by the level table but not found under crates/"));
        }
    }
    if refused.is_empty() {
        writeln!(std::io::stdout().lock(), "layers: {} crates placed, no dependency climbs a level", seen.len())?;
        Ok(())
    } else {
        Err(Failure::standing("crate out of its level, or in the table and not under crates/", &refused))
    }
}

#[test]
fn no_crate_depends_on_a_crate_above_its_level() -> Result<(), Failure> {
    check()
}
