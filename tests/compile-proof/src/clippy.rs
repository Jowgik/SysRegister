// The bans inside the build (compile proof, ADR 0002): every lint of the workspace's ban tables and every path of clippy.toml
// has a seeded program that clippy, run with exactly those tables, must refuse with that lint; a clean seed must pass.
// A ban below forbid, or a ban with no seed, fails the check. Seeds are data files (*.seed), never engine code: each is
// compiled alone, as the library of a probe package whose lint tables are copied from the workspace's at run time.
use crate::corpus::WORK;
use crate::diag::{self, CompileError};
use crate::manifest;
use crate::refusal::Refusal;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub(crate) const SEEDS: &str = "tests/compile-proof/controls/clippy";

#[derive(Debug, Clone)]
pub(crate) enum SeedExpect {
    Clean,
    Refused { code: String, names: Option<String> },
}

#[derive(Debug, Clone)]
pub(crate) struct Seed {
    pub(crate) name: String,
    pub(crate) text: String,
    pub(crate) expect: SeedExpect,
    /// The libraries the seed names, each built at the workspace's pinned version (`// uses: <crate>` lines).
    pub(crate) uses: Vec<String>,
}

impl Seed {
    pub(crate) fn expects(&self) -> String {
        match &self.expect {
            SeedExpect::Clean => String::from("clean"),
            SeedExpect::Refused { code, names: None } => code.clone(),
            SeedExpect::Refused { code, names: Some(path) } => format!("{code} naming {path}"),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Bans {
    lints: Vec<(String, String)>,
    paths: Vec<String>,
}

fn parse_seed(name: &str, text: &str) -> Result<Seed, Refusal> {
    let mut lines = text.lines();
    let Some(expect) = lines.next().and_then(|line| line.strip_prefix("// expect: ")) else {
        return Err(Refusal::SeedHeaderMalformed { seed: name.to_owned() });
    };
    let names = lines.next().and_then(|line| line.strip_prefix("// names: ")).map(str::to_owned);
    let uses: Vec<String> = text.lines().filter_map(|line| line.strip_prefix("// uses: ")).map(str::to_owned).collect();
    let expect = if expect == "clean" { SeedExpect::Clean } else { SeedExpect::Refused { code: expect.to_owned(), names } };
    Ok(Seed { name: name.to_owned(), text: text.to_owned(), expect, uses })
}

pub(crate) fn seeds() -> Result<(Vec<Seed>, Vec<Refusal>), Refusal> {
    let mut files = Vec::new();
    for entry in fs::read_dir(SEEDS).map_err(|e| Refusal::io(SEEDS, &e))? {
        let path = entry.map_err(|e| Refusal::io(SEEDS, &e))?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("seed") {
            files.push(path);
        }
    }
    files.sort();
    let mut seeds = Vec::new();
    let mut refusals = Vec::new();
    for path in files {
        let shown = path.display().to_string();
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).ok_or_else(|| Refusal::SeedHeaderMalformed {
            seed: shown.clone(),
        })?;
        let text = fs::read_to_string(&path).map_err(|e| Refusal::io(&shown, &e))?;
        match parse_seed(&name, &text) {
            Ok(seed) => seeds.push(seed),
            Err(refusal) => refusals.push(refusal),
        }
    }
    Ok((seeds, refusals))
}

fn level_of(value: &str) -> String {
    if let Some(rest) = value.strip_prefix('{')
        && let Some((_, after)) = rest.split_once("level = \"")
        && let Some((level, _)) = after.split_once('"')
    {
        return level.to_owned();
    }
    value.to_owned()
}

pub(crate) fn bans(cargo: &str, clippy_conf: &str) -> Result<Bans, Refusal> {
    let mut lints = manifest::table(cargo, manifest::RUST_LINTS)?;
    for (lint, level) in manifest::table(cargo, manifest::CLIPPY_LINTS)? {
        lints.push((format!("clippy::{lint}"), level_of(&level)));
    }
    let mut paths = Vec::new();
    for line in clippy_conf.lines() {
        let path = line.split_once("path = \"").and_then(|(_, rest)| rest.split_once('"')).map(|(path, _)| path);
        if let Some(path) = path {
            paths.push(path.to_owned());
        }
    }
    Ok(Bans { lints, paths })
}

fn seed_for(seeds: &[Seed], wanted: &str, by_path: bool) -> bool {
    seeds.iter().any(|seed| match &seed.expect {
        SeedExpect::Clean => false,
        SeedExpect::Refused { code, names } => {
            if by_path {
                names.as_deref() == Some(wanted)
            } else {
                code == wanted
            }
        }
    })
}

pub(crate) fn coverage(bans: &Bans, seeds: &[Seed]) -> Vec<Refusal> {
    let mut refusals = Vec::new();
    for (lint, level) in &bans.lints {
        let seeded = seed_for(seeds, lint, false);
        if level == "forbid" {
            if !seeded {
                refusals.push(Refusal::BanWithoutSeed { ban: lint.clone() });
            }
        } else if seeded {
            refusals.push(Refusal::BanNotForbidden { ban: lint.clone(), level: level.clone() });
        }
    }
    for path in &bans.paths {
        if !seed_for(seeds, path, true) {
            refusals.push(Refusal::BanWithoutSeed { ban: path.clone() });
        }
    }
    refusals
}

fn probe_manifest(cargo: &str, package: &str, uses: &[String]) -> Result<String, Refusal> {
    let edition = manifest::edition(cargo)?;
    let lines = |pairs: Vec<(String, String)>| {
        pairs
            .into_iter()
            .flat_map(|(k, v)| {
                let rendered = if v.starts_with('{') { v } else { format!("\"{v}\"") };
                [k, String::from(" = "), rendered, String::from("\n")]
            })
            .collect::<String>()
    };
    let only_bans = |pairs: Vec<(String, String)>| pairs.into_iter().filter(|(_, level)| level_of(level) == "forbid").collect::<Vec<_>>();
    let rust = lines(only_bans(manifest::table(cargo, manifest::RUST_LINTS)?));
    let clippy = lines(only_bans(manifest::table(cargo, manifest::CLIPPY_LINTS)?));
    let pinned = manifest::table(cargo, manifest::DEPENDENCIES)?;
    let mut dependencies = String::new();
    for name in uses {
        let (_, spec) = pinned.iter().find(|(key, _)| key == name).ok_or_else(|| Refusal::LintTableMissing {
            section: format!("{} {name}", manifest::DEPENDENCIES),
        })?;
        let spec = if spec.starts_with('{') { spec.clone() } else { format!("\"{spec}\"") };
        dependencies.extend([name.as_str(), " = ", spec.as_str(), "\n"]);
    }
    Ok(format!(
        "[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"{edition}\"\npublish = false\n\n[workspace]\n\n\
         [dependencies]\n{dependencies}\n[profile.dev]\noverflow-checks = true\n\n[lints.rust]\n{rust}\n[lints.clippy]\n{clippy}"
    ))
}

fn matches_expected(error: &CompileError, code: &str, names: Option<&String>) -> bool {
    if error.code.as_deref() != Some(code) {
        return false;
    }
    match names {
        None => true,
        Some(path) => error.message.contains(&format!("`{path}`")),
    }
}

pub(crate) fn run_seed(cargo: &str, seed: &Seed) -> Result<Vec<Refusal>, Refusal> {
    let package = format!("probe_{}", seed.name.replace(['-', '.'], "_"));
    let dir = PathBuf::from(WORK).join("probe").join(&package);
    let src = dir.join("src");
    let shown = dir.display().to_string();
    fs::create_dir_all(&src).map_err(|e| Refusal::io(&shown, &e))?;
    fs::write(dir.join("Cargo.toml"), probe_manifest(cargo, &package, &seed.uses)?).map_err(|e| Refusal::io(&shown, &e))?;
    fs::write(src.join("lib.rs"), &seed.text).map_err(|e| Refusal::io(&shown, &e))?;
    let conf = std::env::current_dir().map_err(|e| Refusal::io("current directory", &e))?;
    let output = diag::run(
        "cargo clippy",
        Command::new("cargo")
            .args(["clippy", "--quiet", "--message-format=json", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(PathBuf::from(WORK).join("probe-target"))
            .args(["--", "-D", "warnings"])
            .env("CLIPPY_CONF_DIR", conf),
    )?;
    let errors = diag::cargo_errors(&String::from_utf8_lossy(&output.stdout))?;
    let mut got = diag::shown(&errors);
    if got.is_empty() && !output.status.success() {
        got.push(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let name = seed.name.clone();
    Ok(match (&seed.expect, output.status.success()) {
        (SeedExpect::Clean, true) => Vec::new(),
        (SeedExpect::Clean, false) => vec![Refusal::CorrectSeedRefused { seed: name, got }],
        (SeedExpect::Refused { .. }, true) => vec![Refusal::SeedNotRefused { seed: name, expected: seed.expects() }],
        (SeedExpect::Refused { code, names }, false) => {
            if errors.iter().any(|e| matches_expected(e, code, names.as_ref())) {
                Vec::new()
            } else {
                vec![Refusal::SeedRefusedForAnotherReason { seed: name, expected: seed.expects(), got }]
            }
        }
    })
}
