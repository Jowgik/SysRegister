//! Cargo, run in the pinned image: the workspace read once, then each mutant's test binaries run and the result read as typed
//! JSON (cargo's `--message-format=json`). A build that fails is a refusal with its compiler error named, never a kill.

use std::path::Path;
use std::process::{Command, Output};

use serde::Deserialize;
use support::failure::Failure;

use crate::workspace::TestBinary;

const IMAGE: &str = "jowgik-engine-rust:1.99.1";

/// Tests the lane's run skips too (scripts/green.sh): the recovery drill and the load test.
const SKIPPED_TESTS: [&str; 2] = ["recovery", "load_ten_companies"];

/// A run that outlasts this is stuck, which no test can tell from a hang; it is a refusal, not a kill.
const TIMEOUT_SECONDS: &str = "1800";

/// The exit status of `timeout` when it stopped the command.
const TIMED_OUT: i32 = 124;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Reason {
    CompilerMessage,
    CompilerArtifact,
    BuildScriptExecuted,
    BuildFinished,
}

#[derive(Debug, Deserialize)]
enum Level {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "error: internal compiler error")]
    InternalError,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "note")]
    Note,
    #[serde(rename = "help")]
    Help,
    #[serde(rename = "failure-note")]
    FailureNote,
}

impl Level {
    fn stops_the_build(&self) -> bool {
        match self {
            Self::Error | Self::InternalError => true,
            Self::Warning | Self::Note | Self::Help | Self::FailureNote => false,
        }
    }
}

#[derive(Debug, Deserialize)]
struct SpanOfCode {
    file_name: String,
    line_start: usize,
    is_primary: bool,
}

#[derive(Debug, Deserialize)]
struct Diagnostic {
    level: Level,
    message: String,
    spans: Vec<SpanOfCode>,
}

/// One line of cargo's JSON stream.
#[derive(Debug, Deserialize)]
struct CargoLine {
    reason: Reason,
    message: Option<Diagnostic>,
}

/// What one run of the test binaries came to.
#[derive(Debug)]
pub(crate) enum Outcome {
    /// Every test passed.
    Passed,
    /// These tests failed.
    Failed(Vec<String>),
    /// The run did not decide: it names why.
    Refused(String),
}

/// The pinned image, with the mounts and the database every run shares.
#[derive(Debug)]
pub(crate) struct Docker {
    /// The command that gives every run an empty Postgres at `url`: each run's tests make databases of their own and drop
    /// none, so a run on the last run's database fills the disk.
    pub(crate) fresh: String,
    /// The workspace folder that is mounted at /work: the copy being mutated.
    pub(crate) work: String,
    pub(crate) cache: String,
    pub(crate) target: String,
    pub(crate) url: String,
    pub(crate) user: String,
    pub(crate) cpus: String,
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

impl Docker {
    fn run(&self, program_and_args: &[&str]) -> Result<Output, Failure> {
        let (work, cargo, target, database, jobs) = (
            format!("{}:/work", self.work),
            format!("{}:/cargo", self.cache),
            format!("{}:/tgt", self.target),
            format!("DATABASE_URL={}", self.url),
            format!("CARGO_BUILD_JOBS={}", self.cpus),
        );
        let mut args: Vec<&str> = vec![
            "run", "--rm", "--network", "host", "--cpus", &self.cpus, "--user", &self.user, "-e", "HOME=/tmp", "-e", "CARGO_HOME=/cargo", "-e",
            "CARGO_TARGET_DIR=/tgt", "-e", &jobs, "-e", &database, "-v", &work, "-v", &cargo, "-v", &target, "-w", "/work", IMAGE,
        ];
        args.extend_from_slice(program_and_args);
        Command::new("docker").args(&args).output().map_err(|why| Failure::file(Path::new("docker"), why))
    }

    /// `cargo metadata` of the workspace as it is, members only.
    pub(crate) fn metadata(&self) -> Result<Vec<u8>, Failure> {
        let out = self.run(&["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"])?;
        if out.status.success() { Ok(out.stdout) } else { Err(Failure::unequal("how cargo metadata ended", "success", &(out.status, tail(&text(&out.stderr))))) }
    }

    /// The given test binaries built and run once, each package and target named as the workspace holds it.
    pub(crate) fn test(&self, binaries: &[TestBinary]) -> Result<Outcome, Failure> {
        let fresh = Command::new("sh").args(["-c", &self.fresh]).output().map_err(|why| Failure::file(Path::new("sh"), why).within("the fresh database"))?;
        if !fresh.status.success() {
            return Err(Failure::unequal("how the command of the fresh database ended", "success", &(fresh.status, tail(&text(&fresh.stderr)))));
        }
        let mut args: Vec<&str> = vec!["timeout", TIMEOUT_SECONDS, "cargo", "test", "--locked", "--message-format=json", "--no-fail-fast"];
        for binary in binaries {
            args.extend_from_slice(&["-p", &binary.package, "--test", &binary.target]);
        }
        args.push("--");
        for skipped in SKIPPED_TESTS {
            args.extend_from_slice(&["--skip", skipped]);
        }
        let out = self.run(&args)?;
        let stdout = text(&out.stdout);
        let mut errors: Vec<String> = Vec::new();
        let mut failed: Vec<String> = Vec::new();
        for line in stdout.lines() {
            // Cargo's stdout holds two streams: its own JSON, and the test binaries' output. A line that is not a cargo message is
            // the test output; a failed test is read from libtest's exact line shape.
            match serde_json::from_str::<CargoLine>(line) {
                Ok(parsed) => {
                    if let Some(error) = compile_error(&parsed) {
                        errors.push(error);
                    }
                }
                Err(_test_output) => {
                    if let Some(name) = line.strip_prefix("test ").and_then(|rest| rest.strip_suffix(" ... FAILED")) {
                        failed.push(name.to_owned());
                    }
                }
            }
        }
        if !errors.is_empty() {
            return Ok(Outcome::Refused(format!("does not build: {}", errors.iter().take(2).cloned().collect::<Vec<String>>().join(" / "))));
        }
        match out.status.code() {
            Some(0) => Ok(Outcome::Passed),
            Some(TIMED_OUT) => Ok(Outcome::Refused(format!("no result within {TIMEOUT_SECONDS} seconds"))),
            Some(code) if failed.is_empty() => Ok(Outcome::Refused(format!("cargo exited {code} with no failed test: {}", tail(&text(&out.stderr))))),
            Some(_) => Ok(Outcome::Failed(failed)),
            None => Ok(Outcome::Refused(String::from("cargo ended by a signal"))),
        }
    }
}

/// The compiler error of one cargo message with the place of its primary span, when it is one.
fn compile_error(line: &CargoLine) -> Option<String> {
    if line.reason != Reason::CompilerMessage {
        return None;
    }
    let diagnostic = line.message.as_ref()?;
    if !diagnostic.level.stops_the_build() {
        return None;
    }
    match diagnostic.spans.iter().find(|s| s.is_primary) {
        Some(span) => Some(format!("{} at {}:{}", diagnostic.message, span.file_name, span.line_start)),
        None => Some(diagnostic.message.clone()),
    }
}

/// The last three lines of a text, on one line.
fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().rev().take(3).collect();
    lines.into_iter().rev().collect::<Vec<&str>>().join(" / ")
}
