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
use std::io::Write as _;
#[cfg(test)]
use support::failure::Failure;

#[cfg(test)]
fn check() -> std::io::Result<bool> {
    let found = corpus::check_workspace(Path::new(""), Path::new(corpus::PROGRAMS));
    let registered = register::check(Path::new(register::REGISTER), &found.types);
    let per_root: Vec<String> =
        members::CHECKED.iter().map(|root| format!("{root}/ {}", found.members.iter().filter(|dir| dir.starts_with(root)).count())).collect();
    let mut out = std::io::stdout().lock();
    writeln!(out, "engine members read from the workspace's members list: {} ({})", found.members.len(), per_root.join(", "))?;
    writeln!(out, "corpus: {} types held, {} programs", found.types.len(), found.programs.len())?;
    writeln!(out, "register {}: {} invariants held", register::REGISTER, registered.invariants.len())?;
    for refusal in found.refusals.iter().chain(registered.refusals.iter()) {
        writeln!(out, "refused: {refusal}")?;
    }
    Ok(found.refusals.is_empty() && registered.refusals.is_empty())
}

#[cfg(test)]
fn at_root() -> Result<(), Failure> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    std::env::set_current_dir(root).map_err(|why| Failure::file(root, why))
}

#[test]
fn compile_proof_controls_hold() -> Result<(), Failure> {
    at_root()?;
    if controls::run()? { Ok(()) } else { Err(Failure::unequal("whether every control of compile proof held, its lines above", &true, &false)) }
}

#[test]
fn compile_proof_engine_check_holds() -> Result<(), Failure> {
    at_root()?;
    if check()? { Ok(()) } else { Err(Failure::unequal("whether compile proof took the engine, its refusals above", &true, &false)) }
}

// The same programs built twice in the one shared target directory draw the same result (defect row 22, ADR 0004).
#[test]
fn compile_proof_same_program_twice_in_the_shared_target_holds() -> Result<(), Failure> {
    at_root()?;
    let dir = PathBuf::from("tests/compile-proof/controls/corpus/sealed");
    let named = Path::new("tests/compile-proof/controls/named/none");
    let first = corpus::check(std::slice::from_ref(&dir), named);
    let second = corpus::check(std::slice::from_ref(&dir), named);
    if first.types != second.types || first.programs != second.programs || first.refusals != second.refusals {
        return Err(Failure::unequal(
            "the types, programs and refusals the shared target directory drew for the same programs, a second time",
            &(&first.types, &first.programs, &first.refusals),
            &(&second.types, &second.programs, &second.refusals),
        ));
    }
    writeln!(std::io::stdout().lock(), "shared target: {} types and {} programs drew the same result twice", first.types.len(), first.programs.len())?;
    Ok(())
}

// A second run waits for the one holding the shared target directory, never builds beside it (defect row 22, ADR 0004).
#[test]
fn compile_proof_second_run_waits_for_the_shared_target() -> Result<(), Failure> {
    at_root()?;
    let root = PathBuf::from(".");
    let held = shared::acquire(&root)?;
    let (tried_tx, tried_rx) = std::sync::mpsc::channel();
    let (acquired_tx, acquired_rx) = std::sync::mpsc::channel();
    let waiting = std::thread::spawn(move || -> Result<(), Failure> {
        match shared::try_acquire(&root) {
            Ok(None) => {}
            Ok(Some(other)) => {
                drop(other);
                tried_tx.send(true).map_err(|error| Failure::missing("listener for the waiting run's report", &error))?;
                return Err(Failure::unequal("the holders of the shared target directory while the first run holds it", &1, &2));
            }
            Err(refusal) => {
                tried_tx.send(true).map_err(|error| Failure::missing("listener for the waiting run's report", &error))?;
                return Err(Failure::from(refusal));
            }
        }
        tried_tx.send(false).map_err(|error| Failure::missing("listener for the waiting run's report", &error))?;
        let taken = shared::acquire(&root)?;
        acquired_tx.send(()).map_err(|error| Failure::missing("listener for the waiting run's hold", &error))?;
        drop(taken);
        Ok(())
    });
    let shared_instead = tried_rx.recv().map_err(|error| Failure::missing("report of the waiting run", &error))?;
    drop(held);
    if shared_instead {
        return Err(Failure::unequal("whether the second run shared the target directory instead of waiting", &false, &shared_instead));
    }
    acquired_rx.recv().map_err(|error| Failure::missing("hold of the target directory by the second run", &error))?;
    match waiting.join() {
        Ok(result) => result,
        Err(_panicked) => Err(Failure::missing("end of the waiting run", "a thread that panicked")),
    }
}
