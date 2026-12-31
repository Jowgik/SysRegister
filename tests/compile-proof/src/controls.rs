// The negative controls of the three checks (compile proof): each seeded defect must make its check refuse with the kind of
// refusal named here, and nothing else; each correct case must pass. A control that does not hold fails the build.
use crate::clippy::{self, Seed, SeedExpect};
use crate::corpus;
use crate::manifest;
use crate::refusal::{Refusal, RefusalKind};
use crate::register;
use std::io::Write as _;
use std::path::{Path, PathBuf};

const CORPUS: &str = "tests/compile-proof/controls/corpus";
const REGISTERS: &str = "tests/compile-proof/controls/register";
const NAMED: &str = "tests/compile-proof/controls/named";
const WORKSPACES: &str = "tests/compile-proof/controls/workspace";

// A seeded defect names every kind of refusal it must draw, no more and no fewer.
#[derive(Debug, Clone)]
enum Expected {
    Pass,
    Refused(RefusalKind),
    RefusedAll(&'static [RefusalKind]),
}

#[derive(Debug)]
struct Outcome {
    check: &'static str,
    control: String,
    expected: Expected,
    refusals: Vec<Refusal>,
}

impl Outcome {
    fn held(&self) -> bool {
        match self.expected.clone() {
            Expected::Pass => self.refusals.is_empty(),
            Expected::Refused(kind) => !self.refusals.is_empty() && self.refusals.iter().all(|r| r.kind() == kind),
            Expected::RefusedAll(kinds) => {
                self.refusals.iter().all(|r| kinds.contains(&r.kind()))
                    && kinds.iter().all(|kind| self.refusals.iter().any(|r| r.kind() == *kind))
            }
        }
    }
}

fn outcome(check: &'static str, control: String, expected: Expected, result: Result<Vec<Refusal>, Refusal>) -> Outcome {
    let refusals = match result {
        Ok(refusals) => refusals,
        Err(refusal) => vec![refusal],
    };
    Outcome { check, control, expected, refusals }
}

fn clippy_controls(outcomes: &mut Vec<Outcome>) -> Result<(), Refusal> {
    let cargo = manifest::read(manifest::ROOT)?;
    let conf = manifest::read(manifest::CLIPPY_CONF)?;
    let (seeds, malformed) = clippy::seeds()?;
    outcomes.push(outcome("clippy", String::from("every seed has a header"), Expected::Pass, Ok(malformed)));
    for seed in &seeds {
        let control = format!("seed {}: {}", seed.name, seed.expects());
        outcomes.push(outcome("clippy", control, Expected::Pass, clippy::run_seed(&cargo, seed)));
    }
    let bans = clippy::bans(&cargo, &conf)?;
    outcomes.push(outcome("clippy", String::from("every ban forbidden and seeded"), Expected::Pass, Ok(clippy::coverage(&bans, &seeds))));

    let dropped: Vec<Seed> = seeds
        .iter()
        .filter(|s| !matches!(&s.expect, SeedExpect::Refused { code, .. } if code == "clippy::unwrap_used"))
        .cloned()
        .collect();
    let control = String::from("defect: the seed of clippy::unwrap_used removed");
    outcomes.push(outcome("clippy", control, Expected::Refused(RefusalKind::BanWithoutSeed), Ok(clippy::coverage(&bans, &dropped))));

    let weakened = cargo.replace("unwrap_used = \"forbid\"", "unwrap_used = \"deny\"");
    let control = String::from("defect: clippy::unwrap_used lowered to deny");
    let result = clippy::bans(&weakened, &conf).map(|b| clippy::coverage(&b, &seeds));
    outcomes.push(outcome("clippy", control, Expected::Refused(RefusalKind::BanNotForbidden), result));

    let quiet = Seed {
        name: String::from("defect-quiet"),
        text: String::from("pub fn quiet() {}\n"),
        expect: SeedExpect::Refused { code: String::from("clippy::unwrap_used"), names: None },
        uses: Vec::new(),
    };
    let control = String::from("defect: a seed with no banned shape claims clippy::unwrap_used");
    outcomes.push(outcome("clippy", control, Expected::Refused(RefusalKind::SeedNotRefused), clippy::run_seed(&cargo, &quiet)));

    let loud = Seed {
        name: String::from("defect-loud"),
        text: String::from("pub fn add(a: i64, b: i64) -> i64 {\n    a + b\n}\n"),
        expect: SeedExpect::Clean,
        uses: Vec::new(),
    };
    let control = String::from("defect: a seed claimed clean adds unchecked integers");
    outcomes.push(outcome("clippy", control, Expected::Refused(RefusalKind::CorrectSeedRefused), clippy::run_seed(&cargo, &loud)));
    Ok(())
}

fn corpus_controls(outcomes: &mut Vec<Outcome>) {
    let cases = [
        ("sealed", Expected::Pass),
        ("empty", Expected::Pass),
        ("open-tuple", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("open-braced", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("non-exhaustive", Expected::Refused(RefusalKind::CorrectProgramRefused)),
        (
            "unreachable",
            Expected::RefusedAll(&[RefusalKind::WrongProgramRefusedForAnotherReason, RefusalKind::CorrectProgramRefused]),
        ),
        ("unsealable", Expected::Refused(RefusalKind::ShapeNotGenerated)),
        ("private", Expected::Refused(RefusalKind::TypeNotPublic)),
        ("block-local", Expected::Refused(RefusalKind::TypeNotNameable)),
        ("not-send", Expected::Refused(RefusalKind::CorrectProgramRefused)),
        ("lifetime", Expected::Pass),
        ("open-lifetime", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("non-exhaustive-lifetime", Expected::Refused(RefusalKind::CorrectProgramRefused)),
        ("not-send-lifetime", Expected::Refused(RefusalKind::CorrectProgramRefused)),
    ];
    for (name, expected) in cases {
        let found = corpus::check(&[PathBuf::from(CORPUS).join(name)], &Path::new(NAMED).join("none"));
        let control = format!("crate {name}: {} types held, {} programs", found.types.len(), found.programs.len());
        outcomes.push(outcome("corpus", control, expected, Ok(found.refusals)));
    }
    let named = [
        ("held", Expected::Pass),
        ("compiles", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("other-reason", Expected::Refused(RefusalKind::WrongProgramRefusedForAnotherReason)),
        ("right-refused", Expected::Refused(RefusalKind::CorrectProgramRefused)),
        ("no-header", Expected::Refused(RefusalKind::ProgramHeaderMalformed)),
    ];
    for (name, expected) in named {
        let found = corpus::check(&[PathBuf::from(CORPUS).join("sealed")], &Path::new(NAMED).join(name));
        let control = format!("named programs {name}: {} programs", found.programs.len());
        outcomes.push(outcome("corpus", control, expected, Ok(found.refusals)));
    }
}

// Fixture workspaces, each read through its own members list as the real one is: a member under crates/, lanes/ and
// prototypes/ is held to the same corpus, and a members list that could hide a package is refused.
fn workspace_controls(outcomes: &mut Vec<Outcome>) {
    let cases = [
        ("held", Expected::Pass),
        ("open-lane", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("open-prototype", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("open-crate", Expected::Refused(RefusalKind::WrongProgramCompiled)),
        ("unchecked-root", Expected::Refused(RefusalKind::MemberRootUnchecked)),
        ("excluded", Expected::Refused(RefusalKind::MemberExcluded)),
        ("ghost", Expected::Refused(RefusalKind::MemberManifestMissing)),
        ("pattern", Expected::Refused(RefusalKind::MemberPatternUnsupported)),
        ("no-members", Expected::Refused(RefusalKind::MembersMissing)),
        ("unclosed", Expected::Refused(RefusalKind::ListUnreadable)),
        ("unlisted", Expected::Refused(RefusalKind::PackageNotMember)),
    ];
    for (name, expected) in cases {
        let found = corpus::check_workspace(&Path::new(WORKSPACES).join(name), &Path::new(NAMED).join("none"));
        let control = format!(
            "workspace {name}: {} members, {} types held, {} programs",
            found.members.len(),
            found.types.len(),
            found.programs.len()
        );
        outcomes.push(outcome("corpus", control, expected, Ok(found.refusals)));
    }
}

fn register_controls(outcomes: &mut Vec<Outcome>) {
    let sealed = corpus::check(&[PathBuf::from(CORPUS).join("sealed")], &Path::new(NAMED).join("none"));
    let cases = [
        ("correct", Expected::Pass),
        ("unknown-type", Expected::Refused(RefusalKind::TypeHomeNotEngineType)),
        ("missing-check", Expected::Refused(RefusalKind::CheckNotDeclared)),
        ("missing-file", Expected::Refused(RefusalKind::CheckFileMissing)),
        ("duplicate", Expected::Refused(RefusalKind::DuplicateInvariant)),
        ("malformed", Expected::Refused(RefusalKind::RegisterLineMalformed)),
    ];
    for (name, expected) in cases {
        let file = Path::new(REGISTERS).join(format!("{name}.txt"));
        let found = register::check(&file, &sealed.types);
        let control = format!("register {name}: {} invariants held", found.invariants.len());
        let mut refusals = sealed.refusals.clone();
        refusals.extend(found.refusals);
        outcomes.push(outcome("register", control, expected, Ok(refusals)));
    }
    let held = corpus::check_workspace(&Path::new(WORKSPACES).join("held"), &Path::new(NAMED).join("none"));
    let open = corpus::check_workspace(&Path::new(WORKSPACES).join("open-lane"), &Path::new(NAMED).join("none"));
    let workspace_cases = [
        ("workspace-held", &held, Expected::Pass),
        ("workspace-exempt", &held, Expected::Refused(RefusalKind::TypeHomeNotEngineType)),
        (
            "workspace-open-lane",
            &open,
            Expected::RefusedAll(&[RefusalKind::WrongProgramCompiled, RefusalKind::TypeHomeNotEngineType]),
        ),
    ];
    for (name, source, expected) in workspace_cases {
        let file = Path::new(REGISTERS).join(format!("{name}.txt"));
        let found = register::check(&file, &source.types);
        let control = format!("register {name}: {} invariants held", found.invariants.len());
        let mut refusals = source.refusals.clone();
        refusals.extend(found.refusals);
        outcomes.push(outcome("register", control, expected, Ok(refusals)));
    }
}

fn show(expected: Expected) -> String {
    match expected {
        Expected::Pass => String::from("pass"),
        Expected::Refused(kind) => format!("refused {kind:?}"),
        Expected::RefusedAll(kinds) => format!("refused {kinds:?}"),
    }
}

pub(crate) fn run() -> std::io::Result<bool> {
    let mut outcomes = Vec::new();
    if let Err(refusal) = clippy_controls(&mut outcomes) {
        outcomes.push(outcome("clippy", String::from("controls could not run"), Expected::Pass, Err(refusal)));
    }
    corpus_controls(&mut outcomes);
    workspace_controls(&mut outcomes);
    register_controls(&mut outcomes);
    let mut held = Vec::new();
    for found in &outcomes {
        let verdict = if found.held() { "held  " } else { "BROKEN" };
        let kinds: Vec<String> = found.refusals.iter().map(|r| format!("{:?}", r.kind())).collect();
        let got = if kinds.is_empty() { String::from("pass") } else { format!("refused {}", kinds.join(", ")) };
        writeln!(std::io::stdout().lock(), "{verdict} | {:8} | {} | expected {} | got {got}", found.check, found.control, show(found.expected.clone()))?;
        if !found.held() {
            for refusal in &found.refusals {
                writeln!(std::io::stdout().lock(), "         {refusal}")?;
            }
        }
        if found.held() {
            held.push(());
        }
    }
    writeln!(std::io::stdout().lock(), "controls: {} of {} held", held.len(), outcomes.len())?;
    Ok(held.len() == outcomes.len())
}
