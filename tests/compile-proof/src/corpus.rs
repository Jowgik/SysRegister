// The must-not-compile corpus (compile proof), generated per type from the engine's own type list (scan.rs), for every
// engine member of the workspace (members.rs: crates/, lanes/ and prototypes/, read from the members list). For each type:
//   a tuple struct: a program outside the crate that builds it with its constructor; rustc must refuse it, E0603;
//   a braced struct: a program that builds it field by field; rustc must refuse it, E0451 ("field(s) ... of struct ...
//     is/are private");
//   an enum: for each variant, a match that leaves that variant out; rustc must refuse it, E0004;
// and beside them one program that must compile: it names the type (a struct) or matches every variant (an enum).
// Every type with a generated program is also held to Send and Sync (`threads`): a program that must compile requires
//   it of the type, so a type that cannot move between threads or be shared across them fails the build.
// A type with parameters gets the same programs, each a generic function declaring them (scan.rs, `Params`): a lifetime
//   as a lifetime of the function, so each program holds for every lifetime the type can be given.
// Beside the generated programs, named ones: tests/compile-proof/programs/<crate>/<case>.rs, each stating a wrong state
//   the generator cannot (a variant a unit no longer has, a unit made without a part it needs). Its first line is
//   `// expect: <code> <fragment>`, the compiler error it must draw, or `// expect: compiles`, a program that must
//   build beside it.
// A loosened type (a public field, a #[non_exhaustive] enum) turns a wrong program into one that compiles, or the right
// one into one that does not, and the check fails. Fields are filled with `loop {}`, which has every type, so a wrong
// program compiles exactly when the constructor is reachable.
use crate::closure::{self, Linked};
use crate::alone::{self, Expect, expectation};
use crate::diag;
use crate::manifest;
use crate::members;
use crate::refusal::Refusal;
use crate::scan::{self, Shape, TypeDecl, Visibility};
use crate::shared;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) const WORK: &str = "target/compile-proof";
pub(crate) const PROGRAMS: &str = "tests/compile-proof/programs";


#[derive(Debug)]
struct Program {
    ty: String,
    case: String,
    text: String,
    expect: Expect,
}

#[derive(Debug)]
pub(crate) struct Corpus {
    pub(crate) members: Vec<PathBuf>,
    pub(crate) types: Vec<String>,
    pub(crate) programs: Vec<String>,
    pub(crate) refusals: Vec<Refusal>,
}

#[derive(Debug)]
struct Built {
    krate: String,
    rlib: PathBuf,
    // The workspace crates below this one, which a program of it can name beside it.
    below: Vec<Linked>,
    deps: PathBuf,
    programs: PathBuf,
}

fn crate_name(dir: &Path) -> Result<String, Refusal> {
    let manifest = dir.join("Cargo.toml");
    let shown = manifest.display().to_string();
    let text = fs::read_to_string(&manifest).map_err(|e| Refusal::io(&shown, &e))?;
    let mut in_package = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        let name = line.strip_prefix("name = \"").and_then(|rest| rest.strip_suffix('"'));
        if let (true, Some(name)) = (in_package, name) {
            return Ok(name.replace('-', "_"));
        }
    }
    Err(Refusal::CrateUnreadable { dir: dir.display().to_string(), why: String::from("its Cargo.toml names no package") })
}

fn build(dir: &Path, krate: &str) -> Result<Built, Refusal> {
    let target = PathBuf::from(shared::TARGET);
    let seen = closure::seen(&dir.join("Cargo.toml"))?;
    let root = seen.first().ok_or_else(|| Refusal::CrateNotInMetadata { manifest: dir.join("Cargo.toml").display().to_string() })?;
    let root_id = root.id.clone();
    let output = diag::run(
        "cargo build",
        Command::new("cargo")
            .args(["build", "--quiet", "--locked", "--lib", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .arg("--message-format=json-render-diagnostics")
            .arg("--target-dir")
            .arg(&target),
    )?;
    if !output.status.success() {
        return Err(Refusal::CrateBuildFailed {
            krate: krate.to_owned(),
            output: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let rlibs = closure::rlibs(&String::from_utf8_lossy(&output.stdout))?;
    // The one build directory makes a crate fresh when an earlier crate depended on it, and a fresh build uplifts no
    // `debug/lib<krate>.rlib`; the build's own artifact names the library wherever cargo left it.
    let rlib = rlibs
        .get(&root_id)
        .ok_or_else(|| Refusal::DependencyNotBuilt { krate: krate.to_owned(), dependency: krate.to_owned() })?
        .clone();
    let mut below = Vec::new();
    for crate_seen in seen.into_iter().filter(|s| !s.name.is_empty()) {
        let name = crate_seen.name;
        let rlib = rlibs
            .get(&crate_seen.id)
            .ok_or_else(|| Refusal::DependencyNotBuilt { krate: krate.to_owned(), dependency: name.clone() })?;
        below.push(Linked { name, rlib: rlib.clone() });
    }
    let debug = target.join("debug");
    Ok(Built {
        below,
        krate: krate.to_owned(),
        rlib,
        deps: debug.join("deps"),
        programs: target.join("programs"),
    })
}

fn wrong(decl: &TypeDecl, case: String, text: String, code: &'static str, fragment: &'static str) -> Program {
    Program { ty: decl.path.clone(), case, text, expect: Expect::Refused { code: code.to_owned(), fragment: fragment.to_owned() } }
}

fn right(decl: &TypeDecl, text: String) -> Program {
    Program { ty: decl.path.clone(), case: String::from("right"), text, expect: Expect::Compiles }
}

fn arms(path: &str, variants: &[&String]) -> String {
    variants.iter().map(|v| format!("{path}::{v} {{ .. }} => {{}}")).collect::<Vec<_>>().join(", ")
}

fn programs(decl: &TypeDecl) -> Result<Vec<Program>, Refusal> {
    let ty = decl.path.clone();
    if !decl.nameable {
        return Err(Refusal::TypeNotNameable { ty });
    }
    match decl.visibility {
        Visibility::Public => {}
        Visibility::Restricted | Visibility::Private => return Err(Refusal::TypeNotPublic { ty }),
    }
    let p = &decl.path;
    let open = decl.params.args();
    let ty_args = &open;
    let named = format!("pub fn right{open}(v: {p}{ty_args}) -> {p}{ty_args} {{ v }}\n");
    match &decl.shape {
        Shape::Unsealable(why) => Err(Refusal::ShapeNotGenerated { ty, why: why.clone() }),
        Shape::Tuple { fields } => {
            let args = vec!["loop {}"; *fields].join(", ");
            let text = format!("pub fn wrong{open}() -> {p}{ty_args} {{ {p}({args}) }}\n");
            Ok(vec![wrong(decl, String::from("construct"), text, "E0603", "tuple struct constructor"), right(decl, named)])
        }
        Shape::Braced { fields } => {
            let inits = fields.iter().map(|f| format!("{f}: loop {{}}")).collect::<Vec<_>>().join(", ");
            let text = format!("pub fn wrong{open}() -> {p}{ty_args} {{ {p} {{ {inits} }} }}\n");
            Ok(vec![wrong(decl, String::from("construct"), text, "E0451", "private"), right(decl, named)])
        }
        Shape::Enum { variants } => {
            let mut list = Vec::new();
            for omitted in variants {
                let kept: Vec<&String> = variants.iter().filter(|v| *v != omitted).collect();
                let text = format!("pub fn wrong{open}(v: &{p}{ty_args}) {{ match v {{ {} }} }}\n", arms(p, &kept));
                list.push(wrong(decl, format!("omit-{omitted}"), text, "E0004", "non-exhaustive patterns"));
            }
            let all: Vec<&String> = variants.iter().collect();
            list.push(right(decl, format!("pub fn right{open}(v: &{p}{ty_args}) {{ match v {{ {} }} }}\n", arms(p, &all))));
            Ok(list)
        }
    }
}

// Send and Sync, thread safety (docs/design/rust-properties.md): the type moves between threads and is shared across
// them, each type parameter taken as Send and Sync, for every lifetime. A field that is neither (an `Rc`, a `Cell`, a raw
// pointer) makes this program fail to compile and the check refuse the type. A type with a lifetime is taken by reference,
// so the function holds what the type's fields imply (a `&'a T` field implies `T: 'a`) as every user of the type does.
fn threads(decl: &TypeDecl) -> Program {
    let p = &decl.path;
    let ty_args = decl.params.args();
    let bounds: Vec<String> =
        decl.params.lifetimes.iter().cloned().chain(decl.params.types.iter().map(|name| format!("{name}: Send + Sync"))).collect();
    let bounded = if bounds.is_empty() { String::new() } else { format!("<{}>", bounds.join(", ")) };
    let taken = if decl.params.lifetimes.is_empty() { String::new() } else { format!("_: &{p}{ty_args}") };
    let text = format!("fn held<T: Send + Sync>() {{}}\npub fn right{bounded}({taken}) {{ held::<{p}{ty_args}>() }}\n");
    Program { ty: p.clone(), case: String::from("send-sync"), text, expect: Expect::Compiles }
}

fn compile(built: &Built, edition: &str, program: &Program) -> Result<Option<Refusal>, Refusal> {
    let stem = format!("{}.{}", program.ty.replace("::", "__"), program.case);
    let file = built.programs.join(format!("{stem}.rs"));
    let out = built.programs.join(format!("{stem}.rmeta"));
    fs::write(&file, &program.text).map_err(|e| Refusal::io(&file.display().to_string(), &e))?;
    let mut externs = vec![(built.krate.clone(), built.rlib.clone())];
    externs.extend(built.below.iter().map(|linked| (linked.name.clone(), linked.rlib.clone())));
    let (compiled, errors) = alone::rustc(&file, &out, edition, "corpus", &built.deps, &externs)?;
    let ty = program.ty.clone();
    let case = program.case.clone();
    Ok(match (&program.expect, compiled) {
        (Expect::Compiles, true) => None,
        (Expect::Compiles, false) => Some(Refusal::CorrectProgramRefused { ty, got: diag::shown(&errors) }),
        (Expect::Refused { .. }, true) => Some(Refusal::WrongProgramCompiled { ty, case }),
        (Expect::Refused { code, fragment }, false) => {
            if errors.iter().any(|e| e.is(code, fragment)) {
                None
            } else {
                let expected = format!("{code} ({fragment})");
                Some(Refusal::WrongProgramRefusedForAnotherReason { ty, case, expected, got: diag::shown(&errors) })
            }
        }
    })
}

// The named programs of one crate, in file order: none when the crate has no folder under `programs`.
fn named(krate: &str, folder: &Path) -> Result<Vec<Program>, Refusal> {
    let shown = folder.display().to_string();
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|e| Refusal::io(&shown, &e))? {
        files.push(entry.map_err(|e| Refusal::io(&shown, &e))?.path());
    }
    files.sort();
    let mut list = Vec::new();
    for file in files.iter().filter(|f| f.extension().is_some_and(|ext| ext == "rs")) {
        let name = file.display().to_string();
        let text = fs::read_to_string(file).map_err(|e| Refusal::io(&name, &e))?;
        let case = file
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .ok_or_else(|| Refusal::ProgramHeaderMalformed { file: name.clone() })?;
        let expect = expectation(&name, &text)?;
        list.push(Program { ty: krate.to_owned(), case: format!("named-{case}"), text, expect });
    }
    Ok(list)
}

fn check_crate(dir: &Path, named_dir: &Path, edition: &str, corpus: &mut Corpus) -> Result<(), Refusal> {
    let krate = crate_name(dir)?;
    let decls = scan::scan(&krate, dir)?;
    let built = build(dir, &krate)?;
    fs::create_dir_all(&built.programs).map_err(|e| Refusal::io(&built.programs.display().to_string(), &e))?;
    for decl in decls {
        let list = match programs(&decl) {
            Ok(list) => list,
            Err(refusal) => {
                corpus.refusals.push(refusal);
                continue;
            }
        };
        let list: Vec<Program> = list.into_iter().chain([threads(&decl)]).collect();
        let mut held = true;
        for program in &list {
            corpus.programs.push(format!("{}.{}", program.ty, program.case));
            if let Some(refusal) = compile(&built, edition, program)? {
                held = false;
                corpus.refusals.push(refusal);
            }
        }
        if held {
            corpus.types.push(decl.path);
        }
    }
    for program in named(&krate, &named_dir.join(&krate))? {
        corpus.programs.push(format!("{}.{}", program.ty, program.case));
        if let Some(refusal) = compile(&built, edition, &program)? {
            corpus.refusals.push(refusal);
        }
    }
    Ok(())
}

// The corpus of every engine member of the workspace whose manifest is `root/Cargo.toml` (members.rs). A members list that
// cannot be read, or that could hide a package, is one refusal and no corpus.
pub(crate) fn check_workspace(root: &Path, named_dir: &Path) -> Corpus {
    match members::engine_members(root) {
        Ok(dirs) => check(&dirs, named_dir),
        Err(refusal) => Corpus { members: Vec::new(), types: Vec::new(), programs: Vec::new(), refusals: vec![refusal] },
    }
}

// The named programs whose folder is no crate of `dirs`: each is a refusal naming its file, never skipped.
fn unowned(dirs: &[PathBuf], named_dir: &Path) -> Result<Vec<Refusal>, Refusal> {
    let mut owners = Vec::new();
    for dir in dirs {
        owners.push(crate_name(dir)?);
    }
    let shown = named_dir.display().to_string();
    if !named_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut refusals = Vec::new();
    for entry in fs::read_dir(named_dir).map_err(|e| Refusal::io(&shown, &e))? {
        let path = entry.map_err(|e| Refusal::io(&shown, &e))?.path();
        let owned = path.file_name().is_some_and(|name| owners.contains(&name.to_string_lossy().replace('-', "_")));
        if owned {
            continue;
        }
        if path.is_dir() {
            let inner = path.display().to_string();
            for file in fs::read_dir(&path).map_err(|e| Refusal::io(&inner, &e))? {
                let file = file.map_err(|e| Refusal::io(&inner, &e))?.path();
                if file.extension().is_some_and(|ext| ext == "rs") {
                    refusals.push(Refusal::ProgramCrateUnknown { file: file.display().to_string() });
                }
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            refusals.push(Refusal::ProgramCrateUnknown { file: path.display().to_string() });
        }
    }
    Ok(refusals)
}

pub(crate) fn check(dirs: &[PathBuf], named_dir: &Path) -> Corpus {
    let mut corpus = Corpus { members: dirs.to_vec(), types: Vec::new(), programs: Vec::new(), refusals: Vec::new() };
    let hold = match shared::acquire(Path::new("")) {
        Ok(hold) => hold,
        Err(refusal) => {
            corpus.refusals.push(refusal);
            return corpus;
        }
    };
    let edition = match manifest::read(manifest::ROOT).and_then(|text| manifest::edition(&text)) {
        Ok(edition) => edition,
        Err(refusal) => {
            corpus.refusals.push(refusal);
            return corpus;
        }
    };
    match unowned(dirs, named_dir) {
        Ok(refusals) => corpus.refusals.extend(refusals),
        Err(refusal) => corpus.refusals.push(refusal),
    }
    for dir in dirs {
        if let Err(refusal) = check_crate(dir, named_dir, &edition, &mut corpus) {
            corpus.refusals.push(refusal);
        }
    }
    drop(hold);
    corpus
}
