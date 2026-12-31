//! Runs the `sreg` command the arguments name.

use crate::args::{Developer, OPERATOR};
use crate::{Failure, console, deploy, run};
use serde_json::Value;
use std::io::{BufRead, Write};
use std::path::Path;

/// The command `args` names, run: a developer's verb, or an operator's after the word `operator`. `stdin` is read for the body
/// `sign-platform` signs and for an authenticator code the console asks for; `told` is where a person is told what to do. The JSON it
/// prints is returned.
///
/// # Errors
/// `Usage` for arguments of no command; the failures of the verb.
pub fn sreg(args: &[String], stdin: &mut impl BufRead, told: &mut impl Write) -> Result<Value, Failure> {
    match args.split_first() {
        Some((word, operators)) if word == OPERATOR => run(operators, stdin),
        Some(_) | None => Developer::parse(args)?.run(stdin, told),
    }
}

impl Developer {
    /// The command run.
    fn run(self, stdin: &mut impl BufRead, told: &mut impl Write) -> Result<Value, Failure> {
        match self {
            Self::Login { console: named } => console::login(&named.address()?, told),
            Self::Logout {} => console::logout(),
            Self::Whoami {} => console::whoami(),
            Self::ProjectsList {} => console::projects_list(),
            Self::ProjectsCreate { name, description, size } => console::projects_create(name, description, size, stdin, told),
            Self::KeysList { project } => console::keys_list(project),
            Self::KeysCreate { project, environment, name, reason, tag, role } => console::keys_create(project, &environment, &[("name", name), ("reason", reason), ("tag", tag), ("role", role)], stdin, told),
            Self::KeysEnd { project, key } => console::keys_end(project, key),
            Self::Deploy { file, secret, front } => deploy::by_secret(&secret.secret()?, front.front()?, Path::new(&file)),
        }
    }
}
