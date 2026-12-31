//! The mutant runner (bar 13 of docs/design/core-rules.md: every guard removed in turn, some check must fail on each; tooling in
//! Rust, ADR 0002 and ban 15). Usage, from the workspace root, with `DATABASE_URL` naming a running Postgres and `GREEN_CPUS` set:
//!   mutants <scratch folder> <package>...
//! Everything is read from the workspace as it is:
//!   the packages and test binaries from `cargo metadata` (workspace.rs): each mutant runs against the mutated package's own test
//!   targets and the engine's covering binaries when the engine depends on it;
//!   the mutants from the code (generate.rs): each a typed change at a file and line, never a list kept by hand.
//! The workspace is copied once into the scratch folder. A baseline run of the unchanged copy names the tests already red. Each mutant is then
//! written into the copy, its binaries run (run.rs), and the file restored. Killed: a test failed that passed on the baseline. SURVIVED: no such
//! test failed, named by `file:line`. REFUSED: the mutant could not be built or decided, named with its cause, and never counted as killed.

mod generate;
mod run;
mod workspace;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use generate::Mutant;
use run::{Docker, Outcome};
use support::failure::Failure;
use workspace::Workspace;

/// Where cargo's metadata sees the workspace: the mount point of the image.
const MOUNT: &str = "/work";

/// A failure of the run is given back whole, so the process names it on the error stream and ends with a failure.
fn main() -> Result<ExitCode, Failure> {
    let args: Vec<String> = std::env::args().collect();
    match check(&args) {
        Ok(true) => Ok(ExitCode::SUCCESS),
        Ok(false) => Ok(ExitCode::FAILURE),
        Err(why) => Err(why.within("mutants")),
    }
}

fn command(program: &str, args: &[&str]) -> Result<std::process::Output, Failure> {
    Command::new(program).args(args).output().map_err(|why| Failure::file(Path::new(program), why))
}

fn id(flag: &str) -> Result<String, Failure> {
    let out = command("id", &[flag])?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The workspace copied into `copy`, without builds, caches, git or worktrees.
fn copy(root: &str, copy: &str) -> Result<(), Failure> {
    fs::create_dir_all(copy).map_err(|why| Failure::file(Path::new(copy), why))?;
    let script = format!(
        "tar --exclude=./target --exclude=./.cache --exclude=./.git --exclude=./.claude/worktrees --exclude=./build-reports -cf - -C {root} . | tar -xf - -C {copy}"
    );
    let out = command("sh", &["-c", &script])?;
    if out.status.success() { Ok(()) } else { Err(Failure::unequal("how the copy of the workspace ended", "success", &(out.status, String::from_utf8_lossy(&out.stderr)))) }
}

/// What a run of one package came to: the mutants that no test killed, and the ones it could not decide.
#[derive(Debug)]
struct Tally {
    killed: usize,
    survived: Vec<String>,
    refused: Vec<String>,
}

/// One mutant written into the copy and run; the file is restored whatever the run came to.
fn try_mutant(docker: &Docker, tests: &[workspace::TestBinary], m: &Mutant) -> Result<Outcome, Failure> {
    let path = Path::new(&docker.work).join(&m.file);
    let original = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
    let mutated = match m.apply(&original) {
        Ok(text) => text,
        Err(why) => return Ok(Outcome::Refused(why.to_string())),
    };
    fs::write(&path, mutated).map_err(|why| Failure::file(&path, why))?;
    let outcome = docker.test(tests);
    fs::write(&path, original).map_err(|why| Failure::file(&path, why).within("the file of a mutant restored"))?;
    outcome
}

fn package(docker: &Docker, ws: &Workspace, root: &Path, name: &str) -> Result<Tally, Failure> {
    let tests = ws.tests_covering(name)?;
    let covering: Vec<String> = tests.iter().map(|t| format!("{}:{}", t.package, t.target)).collect();
    writeln!(std::io::stdout().lock(), "package {name}: tests {}", covering.join(" "))?;
    // A test already red on the unchanged copy proves nothing about a mutant, so it is named and a mutant is killed only by a test
    // that passed before it.
    let red: Vec<String> = match docker.test(&tests)? {
        Outcome::Passed => Vec::new(),
        Outcome::Failed(names) => names,
        Outcome::Refused(why) => return Err(Failure::missing("result of the package's tests on the unchanged copy", &why).within(name)),
    };
    writeln!(std::io::stdout().lock(), "package {name}: baseline red tests {}: {}", red.len(), red.join(", "))?;
    let mut roots: Vec<PathBuf> = Vec::new();
    for source in ws.source_roots(name)? {
        let relative = Path::new(&source).strip_prefix(MOUNT).map_err(|_not_under| Failure::outside(Path::new(&source), Path::new(MOUNT)))?;
        roots.push(root.join(relative));
    }
    let mutants = generate::of_roots(root, &roots)?;
    writeln!(std::io::stdout().lock(), "package {name}: {} mutants", mutants.len())?;
    let mut tally = Tally { killed: 0, survived: Vec::new(), refused: Vec::new() };
    for m in &mutants {
        match try_mutant(docker, &tests, m)? {
            Outcome::Failed(by) => {
                let fresh: Vec<String> = by.into_iter().filter(|test| !red.contains(test)).collect();
                if fresh.is_empty() {
                    writeln!(std::io::stdout().lock(), "SURVIVED  | {m} | only baseline-red tests failed")?;
                    tally.survived.push(m.to_string());
                } else {
                    tally.killed = tally.killed.checked_add(1).ok_or_else(|| Failure::overflow("the count of mutants"))?;
                    writeln!(std::io::stdout().lock(), "killed    | {m} | {}", fresh.join(", "))?;
                }
            }
            Outcome::Passed => {
                writeln!(std::io::stdout().lock(), "SURVIVED  | {m}")?;
                tally.survived.push(m.to_string());
            }
            Outcome::Refused(why) => {
                writeln!(std::io::stdout().lock(), "REFUSED   | {m} | {why}")?;
                tally.refused.push(format!("{m} | {why}"));
            }
        }
    }
    Ok(tally)
}

fn check(args: &[String]) -> Result<bool, Failure> {
    let [_, scratch, packages @ ..] = args else {
        return Err(Failure::unequal("the arguments", "mutants <scratch folder> <package>...", args));
    };
    if packages.is_empty() {
        return Err(Failure::unequal("the arguments", "mutants <scratch folder> <package>...", args));
    }
    let root_path = std::env::current_dir()?;
    let root = root_path.display().to_string();
    let cpus = std::env::var("GREEN_CPUS").map_err(|why| Failure::variable("GREEN_CPUS", why))?;
    let url = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
    let fresh = std::env::var("MUTANTS_FRESH_DATABASE").map_err(|why| Failure::variable("MUTANTS_FRESH_DATABASE", why))?;
    let user = format!("{}:{}", id("-u")?, id("-g")?);
    let (work, target, cache) = (format!("{scratch}/work"), format!("{scratch}/target"), format!("{root}/.cache/cargo"));
    let reader = Docker { fresh: fresh.clone(), work: root.clone(), cache: cache.clone(), target: target.clone(), url: url.clone(), user: user.clone(), cpus: cpus.clone() };
    fs::create_dir_all(&target).map_err(|why| Failure::file(Path::new(&target), why))?;
    let ws = Workspace::read(&reader.metadata()?)?;
    copy(&root, &work)?;
    let docker = Docker { fresh, work: work.clone(), cache, target: target.clone(), url, user, cpus };
    let mut all = Tally { killed: 0, survived: Vec::new(), refused: Vec::new() };
    let mut ran: Result<(), Failure> = Ok(());
    for name in packages {
        match package(&docker, &ws, &root_path, name) {
            Ok(mut tally) => {
                all.killed = all.killed.checked_add(tally.killed).ok_or_else(|| Failure::overflow("the count of mutants"))?;
                all.survived.append(&mut tally.survived);
                all.refused.append(&mut tally.refused);
            }
            Err(why) => {
                ran = Err(why);
                break;
            }
        }
    }
    fs::remove_dir_all(&work).map_err(|why| Failure::file(Path::new(&work), why))?;
    fs::remove_dir_all(&target).map_err(|why| Failure::file(Path::new(&target), why))?;
    ran?;
    let total = all.killed.checked_add(all.survived.len()).and_then(|n| n.checked_add(all.refused.len())).ok_or_else(|| Failure::overflow("the count of mutants"))?;
    let mut out = std::io::stdout().lock();
    for line in &all.survived {
        writeln!(out, "survivor: {line}")?;
    }
    for line in &all.refused {
        writeln!(out, "refusal: {line}")?;
    }
    writeln!(out, "mutants: {} of {total} killed, {} survived, {} refused", all.killed, all.survived.len(), all.refused.len())?;
    Ok(all.survived.is_empty() && all.refused.is_empty())
}
