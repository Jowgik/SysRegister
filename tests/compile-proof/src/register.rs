// The invariant register (compile proof): every invariant with its one home, a Rust type or an engine check, one a line:
//   <id> | <source> | type <crate>::<path>::<Type>
//   <id> | <source> | check <file> <function>
// A type home must be a type of a checked engine crate whose corpus held; a check home must be a function declared in
// its Rust file (the tokens `fn <function>`, comments and strings not counted). There is no third home. No home is SQL:
// the rules run in the engine (ban 13, founder-rulings.md#no-sql-and-strict-code).
use crate::lex::{Token, lex};
use crate::refusal::Refusal;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(crate) const REGISTER: &str = "tests/compile-proof/register.txt";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Home {
    Type(String),
    Check { file: String, function: String },
}

#[derive(Debug, Clone)]
struct Invariant {
    id: String,
    home: Home,
}

#[derive(Debug)]
pub(crate) struct Registered {
    pub(crate) invariants: Vec<String>,
    pub(crate) refusals: Vec<Refusal>,
}

fn parse(number: usize, line: &str) -> Result<Invariant, Refusal> {
    let malformed = || Refusal::RegisterLineMalformed { line: number, text: line.to_owned() };
    let parts: Vec<&str> = line.split(" | ").map(str::trim).collect();
    let [id, source, home] = parts.as_slice() else {
        return Err(malformed());
    };
    if id.is_empty() || id.contains(char::is_whitespace) || source.is_empty() {
        return Err(malformed());
    }
    let words: Vec<&str> = home.split_whitespace().collect();
    let home = match words.as_slice() {
        ["type", path] => Home::Type((*path).to_owned()),
        ["check", file, function] => Home::Check { file: (*file).to_owned(), function: (*function).to_owned() },
        _ => return Err(malformed()),
    };
    Ok(Invariant { id: (*id).to_owned(), home })
}

fn declares(file: &str, text: &str, function: &str) -> Result<bool, Refusal> {
    let tokens = lex(file, text)?;
    Ok(tokens.windows(2).any(|pair| matches!(pair, [Token::Ident(word), Token::Ident(found)] if word == "fn" && found == function)))
}

fn home_refusal(invariant: &Invariant, types: &[String]) -> Option<Refusal> {
    let id = invariant.id.clone();
    match &invariant.home {
        Home::Type(path) => {
            if types.contains(path) {
                None
            } else {
                Some(Refusal::TypeHomeNotEngineType { id, path: path.clone() })
            }
        }
        Home::Check { file, function } => match fs::read_to_string(file) {
            Err(_missing) if !Path::new(file).is_file() => Some(Refusal::CheckFileMissing { id, file: file.clone() }),
            Err(error) => Some(Refusal::io(file, &error)),
            Ok(text) => match declares(file, &text, function) {
                Ok(true) => None,
                Ok(false) => Some(Refusal::CheckNotDeclared { id, file: file.clone(), name: function.clone() }),
                Err(refusal) => Some(refusal),
            },
        },
    }
}

pub(crate) fn check(file: &Path, types: &[String]) -> Registered {
    let mut registered = Registered { invariants: Vec::new(), refusals: Vec::new() };
    let shown = file.display().to_string();
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            registered.refusals.push(Refusal::io(&shown, &error));
            return registered;
        }
    };
    let mut seen = BTreeSet::new();
    for (number, line) in (1_usize..).zip(text.lines()) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invariant = match parse(number, line) {
            Ok(invariant) => invariant,
            Err(refusal) => {
                registered.refusals.push(refusal);
                continue;
            }
        };
        if !seen.insert(invariant.id.clone()) {
            registered.refusals.push(Refusal::DuplicateInvariant { id: invariant.id });
            continue;
        }
        match home_refusal(&invariant, types) {
            Some(refusal) => registered.refusals.push(refusal),
            None => registered.invariants.push(invariant.id),
        }
    }
    registered
}
