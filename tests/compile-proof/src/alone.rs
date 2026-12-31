// A named program compiled alone, the way the corpus compiles each of its programs (`corpus::compile`): rustc with JSON errors
// against the crates a test binary was built with (its own deps folder), each program held to the first line it states
// (`corpus::expectation`) and its errors read by code (`diag::rustc_errors`). The one driver every program harness of the
// workspace's tests calls; no test carries a rustc driver of its own.
use crate::diag::{self, CompileError};
use crate::refusal::Refusal;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::failure::Failure;

/// A refusal of compile proof, as the failure of the test that asked: it has no code, so it is no `support::row::Coded`.
impl From<Refusal> for Failure {
    #[track_caller]
    fn from(refusal: Refusal) -> Self {
        Self::standing("refusal of compile proof", &[refusal])
    }
}

/// The workspace crates a program of the engine's tests may name, each linked by its newest rlib in the deps folder.
pub const ENGINE: [&str; 11] = ["action", "base", "engine", "node", "operators", "record", "seal", "store", "transaction", "trigger", "unit"];

/// What a named program states on its first line: that it compiles, or the error code and the part of the message rustc must refuse
/// it with.
#[derive(Debug, Clone)]
pub enum Expect {
    /// `// expect: <code> <fragment>`.
    Refused {
        /// The error code.
        code: String,
        /// A part of the message.
        fragment: String,
    },
    /// `// expect: compiles`.
    Compiles,
}

/// The expectation a named program states on its first line, the one reading of it (the corpus and `check` alike).
///
/// # Errors
/// `ProgramHeaderMalformed` when the first line is not `// expect: compiles` or `// expect: <code> <fragment>`.
pub fn expectation(file: &str, text: &str) -> Result<Expect, Refusal> {
    let malformed = || Refusal::ProgramHeaderMalformed { file: file.to_owned() };
    let words = text.lines().next().and_then(|line| line.strip_prefix("// expect: ")).ok_or_else(malformed)?;
    if words == "compiles" {
        return Ok(Expect::Compiles);
    }
    let (code, fragment) = words.split_once(' ').ok_or_else(malformed)?;
    if code.is_empty() || fragment.trim().is_empty() {
        return Err(malformed());
    }
    Ok(Expect::Refused { code: code.to_owned(), fragment: fragment.trim().to_owned() })
}

/// The edition every program is compiled under.
const EDITION: &str = "2024";

/// The named programs of the workspace, by crate (`tests/compile-proof/programs/<crate>/<case>.rs`).
#[must_use]
pub fn programs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("programs")
}

/// The deps folder of the running test binary: the crates it was built with.
///
/// # Errors
/// When the binary's own path or its folder cannot be read.
pub fn deps() -> Result<PathBuf, Failure> {
    let exe = std::env::current_exe()?;
    exe.parent().map(Path::to_path_buf).ok_or_else(|| Failure::missing("folder of the test binary", &exe))
}

/// The newest rlib of `name` in `deps`: a rebuilt crate leaves its older rlibs beside it.
///
/// # Errors
/// When the folder cannot be read or holds no rlib of `name`.
pub fn newest_rlib(deps: &Path, name: &str) -> Result<PathBuf, Failure> {
    let prefix = format!("lib{name}-");
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(deps).map_err(|why| Failure::file(deps, why))? {
        let path = entry.map_err(|why| Failure::file(deps, why))?.path();
        let file = path.file_name().and_then(|file| file.to_str()).map(str::to_owned);
        if path.extension().is_some_and(|extension| extension == "rlib") && file.as_deref().is_some_and(|file| file.starts_with(&prefix)) {
            let modified = std::fs::metadata(&path).and_then(|meta| meta.modified()).map_err(|why| Failure::file(&path, why))?;
            found.push((modified, path));
        }
    }
    found.sort();
    found.pop().map(|(_time, path)| path).ok_or_else(|| Failure::missing("rlib of this crate in the folder", &(name, deps)))
}

/// The program at `path` compiled alone against `crates`, its output under `out`: `Ok` naming what it did when it did what its
/// first line says, `Err` naming what it did instead.
///
/// # Errors
/// When the program does not do what its first line says, or when it cannot be read or compiled at all.
pub fn check(path: &Path, crates: &[&str], out: &Path) -> Result<String, Failure> {
    let file = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|why| Failure::file(path, why))?;
    let expect = expectation(&file, &text)?;
    let deps = deps()?;
    std::fs::create_dir_all(out).map_err(|why| Failure::file(out, why))?;
    let stem = path.file_stem().map(|stem| stem.to_string_lossy().replace('-', "_")).ok_or_else(|| Failure::missing("file name", path))?;
    let mut externs = Vec::with_capacity(crates.len());
    for krate in crates {
        externs.push(((*krate).to_owned(), newest_rlib(&deps, krate)?));
    }
    let (compiled, errors) = rustc(path, &out.join(format!("{stem}.rmeta")), EDITION, &stem, &deps, &externs)?;
    match (&expect, compiled) {
        (Expect::Compiles, true) => Ok(format!("{file}: compiles, as it says")),
        (Expect::Compiles, false) => Err(Failure::standing("compile error of a program that says it compiles", &diag::shown(&errors)).within(path)),
        (Expect::Refused { .. }, true) => Err(Failure::unequal("what rustc did with the program", &expect, "compiled").within(path)),
        (Expect::Refused { code, fragment }, false) => {
            if errors.iter().any(|error| error.is(code, fragment)) {
                Ok(format!("{file}: refused with {code}, as it says"))
            } else {
                Err(Failure::unequal("what rustc did with the program", &expect, &diag::shown(&errors)).within(path))
            }
        }
    }
}

/// The one rustc call of a program compiled alone, the corpus's and `check`'s: `file` compiled as the library `name` to metadata at
/// `out`, with JSON errors, its dependencies found in `deps` and each of `externs` named by its rlib. Whether it compiled, and the
/// errors rustc gave, read by code.
///
/// # Errors
/// `Io` when rustc cannot be run; `DiagnosticUnreadable` for an error line that is no JSON diagnostic.
pub fn rustc(file: &Path, out: &Path, edition: &str, name: &str, deps: &Path, externs: &[(String, PathBuf)]) -> Result<(bool, Vec<CompileError>), Refusal> {
    let mut command = Command::new("rustc");
    let _flags = command
        .args(["--edition", edition, "--crate-type", "lib", "--crate-name", name, "--emit=metadata", "--error-format=json", "-L"])
        .arg(format!("dependency={}", deps.display()));
    for (krate, rlib) in externs {
        let _extern = command.arg("--extern").arg(format!("{krate}={}", rlib.display()));
    }
    let _output = command.arg("-o").arg(out).arg(file);
    let done = diag::run("rustc", &mut command)?;
    let errors = diag::rustc_errors(&String::from_utf8_lossy(&done.stderr))?;
    Ok((done.status.success(), errors))
}

/// Every program of `named`, each compiled alone: `("own", file)` is a file of `own`, `(folder, file)` one of the workspace's named
/// programs of that crate's folder. Each result printed under `item`; every failure listed.
///
/// # Errors
/// Every failure, when any program did not do what its first line says.
pub fn all(item: &str, own: &Path, out: &Path, named: &[(&str, &str)], crates: &[&str]) -> Result<(), Failure> {
    let mut failed = Vec::new();
    for (folder, file) in named {
        let path = if *folder == "own" { own.join(file) } else { programs().join(folder).join(file) };
        match check(&path, crates, out) {
            Ok(said) => writeln!(std::io::stdout().lock(), "[compile_proof_{item}] {said}")?,
            Err(said) => {
                writeln!(std::io::stdout().lock(), "[compile_proof_{item}] FAIL {said}")?;
                failed.push(said);
            }
        }
    }
    writeln!(std::io::stdout().lock(), "[compile_proof_{item}] {} programs, {} failed", named.len(), failed.len())?;
    if failed.is_empty() { Ok(()) } else { Err(Failure::standing("program that did not do what its first line says", &failed)) }
}
