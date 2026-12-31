//! The workspace as cargo describes it: `cargo metadata` read as typed JSON. The packages, their test targets and what depends on
//! what come from here and nowhere else; no name of a package or a test target is kept by hand but the covering list below.

use serde::Deserialize;
use support::failure::Failure;

/// The package whose test binaries cover the crates under it: every one of its test targets but the load targets.
const COVERING: [&str; 1] = ["engine"];

/// Test targets that measure load, not behaviour; no mutant is run against them (bar 14 owns them).
const LOAD_TARGETS: [&str; 2] = ["wide-measure", "speed_memory"];

/// What `cargo metadata --no-deps` returns for the workspace: its members, one entry each.
#[derive(Debug, Deserialize)]
pub(crate) struct Workspace {
    packages: Vec<Package>,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
    targets: Vec<Target>,
}

#[derive(Debug, Deserialize)]
struct Dependency {
    name: String,
    /// Absent for a normal dependency.
    kind: Option<DependencyKind>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum DependencyKind {
    Dev,
    Build,
}

#[derive(Debug, Deserialize)]
struct Target {
    name: String,
    kind: Vec<TargetKind>,
    src_path: String,
}

/// Every kind cargo names; a kind not listed fails the read, so a new one is seen, not skipped.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum TargetKind {
    Lib,
    Rlib,
    Dylib,
    Cdylib,
    Staticlib,
    ProcMacro,
    Bin,
    Example,
    Test,
    Bench,
    CustomBuild,
}

/// One test binary to run: the package and the target name `cargo test -p <package> --test <target>` takes.
#[derive(Debug)]
pub(crate) struct TestBinary {
    pub(crate) package: String,
    pub(crate) target: String,
}

impl Workspace {
    pub(crate) fn read(json: &[u8]) -> Result<Self, Failure> {
        serde_json::from_slice(json).map_err(|why| Failure::from(why).within("the typed shape of cargo metadata"))
    }

    fn package(&self, name: &str) -> Result<&Package, Failure> {
        self.packages.iter().find(|p| p.name == name).ok_or_else(|| Failure::missing("package of this name in the workspace", name))
    }

    /// True when `from` reaches `to` through normal or dev dependencies between workspace members, itself included.
    fn reaches(&self, from: &str, to: &str) -> Result<bool, Failure> {
        let mut seen: Vec<&str> = Vec::new();
        let mut open: Vec<&str> = vec![from];
        while let Some(name) = open.pop() {
            if name == to {
                return Ok(true);
            }
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            for dependency in &self.package(name)?.dependencies {
                let linked = match dependency.kind {
                    None | Some(DependencyKind::Dev) => true,
                    Some(DependencyKind::Build) => false,
                };
                if linked && self.packages.iter().any(|p| p.name == dependency.name) {
                    open.push(dependency.name.as_str());
                }
            }
        }
        Ok(false)
    }

    /// The root source files of a package's library, binary and macro targets, as cargo's metadata gives them.
    pub(crate) fn source_roots(&self, package: &str) -> Result<Vec<String>, Failure> {
        let mut paths: Vec<String> = Vec::new();
        for target in &self.package(package)?.targets {
            let built = target.kind.iter().any(|k| *k == TargetKind::Lib || *k == TargetKind::Bin || *k == TargetKind::ProcMacro);
            if built && !paths.contains(&target.src_path) {
                paths.push(target.src_path.clone());
            }
        }
        Ok(paths)
    }

    /// Every test binary that covers `package`: its own test targets, and every test target of each covering package that
    /// reaches it, the load targets left out.
    pub(crate) fn tests_covering(&self, package: &str) -> Result<Vec<TestBinary>, Failure> {
        let mut found: Vec<TestBinary> = Vec::new();
        let mut holders = vec![package];
        for covering in COVERING {
            if self.reaches(covering, package)? && !holders.contains(&covering) {
                holders.push(covering);
            }
        }
        for holder in holders {
            for target in &self.package(holder)?.targets {
                if target.kind.contains(&TargetKind::Test) && !LOAD_TARGETS.contains(&target.name.as_str()) {
                    found.push(TestBinary { package: holder.to_owned(), target: target.name.clone() });
                }
            }
        }
        if found.is_empty() {
            return Err(Failure::missing("test binary that covers this package", package));
        }
        Ok(found)
    }
}
