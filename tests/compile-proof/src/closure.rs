// What a program meets (compile proof): the crate it is written against and every workspace crate that crate can see.
// The workspace is read with `cargo metadata` and the build with `cargo build --message-format=json`, both typed JSON; no
// text is matched. A program is compiled with `--extern` for exactly these crates, so a crate that sits above or beside
// its own is not in reach, and a type of a crate below it is.
use crate::diag;
use crate::refusal::Refusal;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

// One crate a program can name: the name it is named by and the package that holds it.
#[derive(Debug, Clone)]
pub(crate) struct Seen {
    pub(crate) name: String,
    pub(crate) id: String,
}

// A crate a program is linked against.
#[derive(Debug, Clone)]
pub(crate) struct Linked {
    pub(crate) name: String,
    pub(crate) rlib: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    workspace_members: Vec<String>,
    resolve: Option<Resolve>,
}

#[derive(Debug, Deserialize)]
struct Resolve {
    root: Option<String>,
    nodes: Vec<Node>,
}

#[derive(Debug, Deserialize)]
struct Node {
    id: String,
    deps: Vec<Dep>,
}

// `dep_kinds`: one map per way the dependency is declared, `kind` null for a normal dependency, "dev" or "build" for the
// others, and `target` null or the platform it is for.
#[derive(Debug, Deserialize)]
struct Dep {
    name: String,
    pkg: String,
    #[serde(rename = "dep_kinds")]
    kinds: Vec<BTreeMap<String, Option<String>>>,
}

impl Dep {
    fn is_normal(&self) -> bool {
        self.kinds.iter().any(|kind| kind.get("kind").is_some_and(Option::is_none))
    }
}

#[derive(Debug, Deserialize)]
struct Message {
    reason: String,
    package_id: Option<String>,
    target: Option<Target>,
    filenames: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct Target {
    kind: Vec<String>,
    name: String,
}

fn unreadable(line: &str, error: &serde_json::Error) -> Refusal {
    Refusal::DiagnosticUnreadable { line: line.to_owned(), error: error.to_string() }
}

// The crate whose manifest is `manifest` (first, with an empty name: it is named by its own package) and every workspace
// crate it depends on, directly or not, by normal dependency.
pub(crate) fn seen(manifest: &Path) -> Result<Vec<Seen>, Refusal> {
    let shown = manifest.display().to_string();
    let output = diag::run(
        "cargo metadata",
        Command::new("cargo").args(["metadata", "--format-version", "1", "--locked", "--offline", "--manifest-path"]).arg(manifest),
    )?;
    if !output.status.success() {
        return Err(Refusal::MetadataFailed { manifest: shown, output: String::from_utf8_lossy(&output.stderr).into_owned() });
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let metadata: Metadata = serde_json::from_str(&text).map_err(|e| unreadable(&shown, &e))?;
    let missing = || Refusal::CrateNotInMetadata { manifest: shown.clone() };
    let resolve = metadata.resolve.ok_or_else(missing)?;
    let root = resolve.root.clone().ok_or_else(missing)?;
    let members: BTreeSet<&String> = metadata.workspace_members.iter().collect();
    let nodes: BTreeMap<&String, &Node> = resolve.nodes.iter().map(|node| (&node.id, node)).collect();
    let mut found = vec![Seen { name: String::new(), id: root.clone() }];
    let mut done: BTreeSet<String> = BTreeSet::from([root.clone()]);
    let mut queue = vec![root];
    while let Some(id) = queue.pop() {
        let node = nodes.get(&id).ok_or_else(missing)?;
        for dep in node.deps.iter().filter(|dep| dep.is_normal() && members.contains(&dep.pkg)) {
            if done.insert(dep.pkg.clone()) {
                found.push(Seen { name: dep.name.clone(), id: dep.pkg.clone() });
                queue.push(dep.pkg.clone());
            }
        }
    }
    Ok(found)
}

// The library file of each package a `cargo build --message-format=json` built, by package id.
pub(crate) fn rlibs(stdout: &str) -> Result<BTreeMap<String, PathBuf>, Refusal> {
    let mut found = BTreeMap::new();
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let message: Message = serde_json::from_str(line).map_err(|e| unreadable(line, &e))?;
        if message.reason != "compiler-artifact" {
            continue;
        }
        let is_lib = message.target.as_ref().is_some_and(|t| t.kind.iter().any(|k| k == "lib") && !t.name.is_empty());
        let rlib = message.filenames.iter().flatten().find(|f| std::path::Path::new(f).extension().is_some_and(|extension| extension == "rlib"));
        if let (true, Some(id), Some(rlib)) = (is_lib, message.package_id, rlib) {
            found.extend([(id, PathBuf::from(rlib))]);
        }
    }
    Ok(found)
}
