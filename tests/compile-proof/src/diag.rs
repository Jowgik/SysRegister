// The compiler's own messages, read as JSON (rustc --error-format=json, cargo --message-format=json). A check reads which
// error came back by its code, never by the text a person reads.
use crate::refusal::Refusal;
use serde::Deserialize;
use std::process::{Command, Output};

#[derive(Debug, Deserialize)]
struct CargoLine {
    reason: String,
    message: Option<Diagnostic>,
}

#[derive(Debug, Deserialize)]
struct Diagnostic {
    message: Option<String>,
    code: Option<Code>,
    level: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Code {
    code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    pub code: Option<String>,
    pub message: String,
}

impl CompileError {
    #[must_use]
    pub fn show(&self) -> String {
        match &self.code {
            Some(code) => format!("[{code}] {}", self.message),
            None => self.message.clone(),
        }
    }

    /// Whether this is the error a program names: its code and a part of its message, or, for `error:`, an error rustc gives no
    /// code (a struct literal over private fields in rustc 1.99) with that part of its message.
    #[must_use]
    pub fn is(&self, code: &str, fragment: &str) -> bool {
        if code == "error:" { self.code.is_none() && self.message.contains(fragment) } else { self.code.as_deref() == Some(code) && self.message.contains(fragment) }
    }
}

fn error_of(diagnostic: Diagnostic) -> Option<CompileError> {
    if diagnostic.level.as_deref() != Some("error") {
        return None;
    }
    let message = diagnostic.message?;
    Some(CompileError { code: diagnostic.code.map(|c| c.code), message })
}

fn unreadable(line: &str, error: &serde_json::Error) -> Refusal {
    Refusal::DiagnosticUnreadable { line: line.to_owned(), error: error.to_string() }
}

/// The errors of `rustc --error-format=json`: one diagnostic per line of stderr.
///
/// # Errors
/// `DiagnosticUnreadable`, for a line that is no diagnostic.
pub fn rustc_errors(stderr: &str) -> Result<Vec<CompileError>, Refusal> {
    let mut errors = Vec::new();
    for line in stderr.lines().filter(|l| !l.trim().is_empty()) {
        let diagnostic: Diagnostic = serde_json::from_str(line).map_err(|e| unreadable(line, &e))?;
        errors.extend(error_of(diagnostic));
    }
    Ok(errors)
}

/// The errors of `cargo --message-format=json`: one message per line of stdout; compiler messages carry a diagnostic.
///
/// # Errors
/// `DiagnosticUnreadable`, for a line that is no message.
pub fn cargo_errors(stdout: &str) -> Result<Vec<CompileError>, Refusal> {
    let mut errors = Vec::new();
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let parsed: CargoLine = serde_json::from_str(line).map_err(|e| unreadable(line, &e))?;
        if parsed.reason == "compiler-message" {
            errors.extend(parsed.message.and_then(error_of));
        }
    }
    Ok(errors)
}

/// What `command` gave, run to its end; `what` names it.
///
/// # Errors
/// `Io`, when it cannot be started.
pub fn run(what: &str, command: &mut Command) -> Result<Output, Refusal> {
    command.output().map_err(|e| Refusal::io(what, &e))
}

pub fn shown(errors: &[CompileError]) -> Vec<String> {
    errors.iter().map(CompileError::show).collect()
}
