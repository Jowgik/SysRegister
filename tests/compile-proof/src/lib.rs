// Compile proof's checks (bar 11 of core-rules.md), run by `cargo test` with the other bars' checks; clippy,
// with every ban forbidden, is the lint step before any test compiles. Two tests:
//   controls: each check against its seeded defects (must refuse, with the named refusal) and its correct cases (must
//     pass);
//   engine: the must-not-compile corpus generated for every type of every engine member of the workspace (crates/,
//     lanes/ and prototypes/, read from the root Cargo.toml's members list), and the invariant register against those
//     types.
// The checks read paths from the workspace root, so each test runs there. Beside them, `alone`: the one driver that compiles a
// named program by itself, which every program harness of the workspace's tests calls.

pub mod alone;
#[cfg(test)]
mod clippy;
#[cfg(test)]
mod closure;
#[cfg(test)]
mod controls;
#[cfg(test)]
mod corpus;
pub mod diag;
#[cfg(test)]
mod lex;
#[cfg(test)]
mod manifest;
#[cfg(test)]
mod members;
pub mod refusal;
#[cfg(test)]
mod register;
#[cfg(test)]
mod scan;
#[cfg(test)]
mod shared;

#[cfg(test)]
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
fn check() -> bool {
    let found = corpus::check_workspace(Path::new(""), Path::new(corpus::PROGRAMS));
    let registered = register::check(Path::new(register::REGISTER), &found.types);
    let per_root: Vec<String> =
        members::CHECKED.iter().map(|root| format!("{root}/ {}", found.members.iter().filter(|dir| dir.starts_with(root)).count())).collect();
    println!("engine members read from the workspace's members list: {} ({})", found.members.len(), per_root.join(", "));
    println!("corpus: {} types held, {} programs", found.types.len(), found.programs.len());
    println!("register {}: {} invariants held", register::REGISTER, registered.invariants.len());
    for refusal in found.refusals.iter().chain(registered.refusals.iter()) {
        println!("refused: {refusal}");
    }
    found.refusals.is_empty() && registered.refusals.is_empty()
}

#[cfg(test)]
fn at_root() -> Result<(), String> {
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .map_err(|e| format!("cannot enter the workspace root: {e}"))
}

#[test]
fn compile_proof_controls_hold() -> Result<(), String> {
    at_root()?;
    if controls::run() { Ok(()) } else { Err(String::from("a control of compile proof did not hold; its lines are above")) }
}

#[test]
fn compile_proof_engine_check_holds() -> Result<(), String> {
    at_root()?;
    if check() { Ok(()) } else { Err(String::from("compile proof refused the engine; its refusals are above")) }
}

// The same programs built twice in the one shared target directory draw the same result (defect row 22, ADR 0004).
#[test]
fn compile_proof_same_program_twice_in_the_shared_target_holds() -> Result<(), String> {
    at_root()?;
    let dir = PathBuf::from("tests/compile-proof/controls/corpus/sealed");
    let named = Path::new("tests/compile-proof/controls/named/none");
    let first = corpus::check(std::slice::from_ref(&dir), named);
    let second = corpus::check(std::slice::from_ref(&dir), named);
    if first.types != second.types || first.programs != second.programs || first.refusals != second.refusals {
        return Err(String::from("the shared target directory drew two results for the same programs"));
    }
    println!("shared target: {} types and {} programs drew the same result twice", first.types.len(), first.programs.len());
    Ok(())
}

// A second run waits for the one holding the shared target directory, never builds beside it (defect row 22, ADR 0004).
#[test]
fn compile_proof_second_run_waits_for_the_shared_target() -> Result<(), String> {
    at_root()?;
    let root = PathBuf::from(".");
    let held = shared::acquire(&root).map_err(|refusal| refusal.to_string())?;
    let (tried_tx, tried_rx) = std::sync::mpsc::channel();
    let (acquired_tx, acquired_rx) = std::sync::mpsc::channel();
    let waiting = std::thread::spawn(move || -> Result<(), String> {
        match shared::try_acquire(&root) {
            Ok(None) => {}
            Ok(Some(other)) => {
                drop(other);
                tried_tx.send(true).map_err(|error| format!("the waiting run could not report: {error}"))?;
                return Err(String::from("a second run held the shared target directory while the first held it"));
            }
            Err(refusal) => {
                tried_tx.send(true).map_err(|error| format!("the waiting run could not report: {error}"))?;
                return Err(refusal.to_string());
            }
        }
        tried_tx.send(false).map_err(|error| format!("the waiting run could not report: {error}"))?;
        let hold = shared::acquire(&root).map_err(|refusal| refusal.to_string())?;
        acquired_tx.send(()).map_err(|error| format!("the waiting run could not report its hold: {error}"))?;
        drop(hold);
        Ok(())
    });
    let shared_instead = tried_rx.recv().map_err(|error| format!("the waiting run did not report: {error}"))?;
    drop(held);
    if shared_instead {
        return Err(String::from("a second run shared the target directory instead of waiting"));
    }
    acquired_rx.recv().map_err(|error| format!("a second run never acquired the target directory: {error}"))?;
    match waiting.join() {
        Ok(result) => result,
        Err(_panicked) => Err(String::from("the waiting run did not finish")),
    }
}
