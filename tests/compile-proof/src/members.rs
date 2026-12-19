// The engine's members (compile proof): every package the workspace names under crates/, lanes/ and prototypes/, read from
// the workspace's own members list (the root Cargo.toml) on every run, never from a folder name kept by hand. The corpus,
// its controls and the register read the types of exactly these packages.
//   a member under a checked root (crates, lanes, prototypes) is an engine member;
//   a member under an exempt root (tests, tools) is the build's own and holds no engine type;
//   a member under any other root is refused, so a new root cannot be missed;
//   a `[workspace] exclude` under a checked root is refused, so no package can opt out;
//   a package under a checked root that the members list does not name is refused, so a folder added without a member
//   entry cannot be missed.
use crate::manifest;
use crate::refusal::Refusal;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const CHECKED: [&str; 3] = ["crates", "lanes", "prototypes"];
const EXEMPT: [&str; 2] = ["tests", "tools"];

// The first folder of a member path: `lanes/*` is under `lanes`.
fn root_of(entry: &str) -> &str {
    match entry.split_once('/') {
        Some((top, _)) => top,
        None => entry,
    }
}

// The packages a `root/*` member names: each folder of `root` that holds a Cargo.toml, as cargo reads the glob. A root that
// does not exist names none.
fn glob(parent: &Path, found: &mut BTreeSet<PathBuf>) -> Result<(), Refusal> {
    if !parent.is_dir() {
        return Ok(());
    }
    let shown = parent.display().to_string();
    for entry in fs::read_dir(parent).map_err(|e| Refusal::io(&shown, &e))? {
        let path = entry.map_err(|e| Refusal::io(&shown, &e))?.path();
        if path.join("Cargo.toml").is_file() {
            found.extend([path]);
        }
    }
    Ok(())
}

// Every package folder of a checked root, one level down, that the members list left out.
fn unlisted(root: &Path, listed: &BTreeSet<PathBuf>) -> Result<(), Refusal> {
    for name in CHECKED {
        let mut all = BTreeSet::new();
        glob(&root.join(name), &mut all)?;
        if let Some(stray) = all.difference(listed).next() {
            return Err(Refusal::PackageNotMember { dir: stray.display().to_string() });
        }
    }
    Ok(())
}

// The engine members of the workspace whose manifest is `root/Cargo.toml`, sorted, as paths under `root`.
pub(crate) fn engine_members(root: &Path) -> Result<Vec<PathBuf>, Refusal> {
    let manifest_path = root.join(manifest::ROOT);
    let shown = manifest_path.display().to_string();
    let text = fs::read_to_string(&manifest_path).map_err(|e| Refusal::io(&shown, &e))?;
    let members = manifest::workspace_list(&text, "members")?.ok_or(Refusal::MembersMissing { manifest: shown })?;
    let excluded = manifest::workspace_list(&text, "exclude")?;
    for member in excluded.iter().flatten() {
        if CHECKED.contains(&root_of(member)) {
            return Err(Refusal::MemberExcluded { member: member.clone() });
        }
    }
    let mut found = BTreeSet::new();
    for member in &members {
        let top = root_of(member);
        if EXEMPT.contains(&top) {
            continue;
        }
        if !CHECKED.contains(&top) {
            return Err(Refusal::MemberRootUnchecked { member: member.clone() });
        }
        if member.contains(['?', '[', '{', '\\']) {
            return Err(Refusal::MemberPatternUnsupported { member: member.clone() });
        }
        match member.strip_suffix("/*") {
            Some(parent) if !parent.contains('*') => glob(&root.join(parent), &mut found)?,
            Some(_) => return Err(Refusal::MemberPatternUnsupported { member: member.clone() }),
            None if member.contains('*') => return Err(Refusal::MemberPatternUnsupported { member: member.clone() }),
            None => {
                let dir = root.join(member);
                if !dir.join("Cargo.toml").is_file() {
                    return Err(Refusal::MemberManifestMissing { member: member.clone() });
                }
                found.extend([dir]);
            }
        }
    }
    unlisted(root, &found)?;
    Ok(found.into_iter().collect())
}
