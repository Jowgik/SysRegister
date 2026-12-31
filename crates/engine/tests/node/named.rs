//! Core-rules.md bar 5, for every coded refusal of the node, trigger and action units: a test of the workspace names it, by its
//! code or by its variant, so the check behind a refusal cannot be deleted with nothing failing. The three lists are read
//! from the enums' own `coded!` tables in the source (`ban::table`), so a variant added later is held at once. The test sources are read with plain string search: a line that
//! is a comment does not count, and a variant name that two of the units both give counts, by its name, only in a file that
//! names that unit's own refusal path (`trigger::refusal`), as the name alone cannot say which unit's check a test drove. A
//! test that merely names a refusal is not proof it drives it; the proof is the `correct_` test beside the check (node,
//! trigger and action `bars.rs`).

use action::refusal::Refusal as ActionRefusal;
use node::refusal::Refusal as NodeRefusal;
use std::fs;
use std::path::Path;
use support::failure::Failure;
use trigger::refusal::Refusal as TriggerRefusal;

/// One coded refusal of a unit.
struct Coded {
    unit: &'static str,
    variant: String,
    code: &'static str,
}

/// A coded refusal no public path reaches, with the read that shows it: dead code until the founder removes it (it is his
/// call, not a test's). It must be named by no test, so the day a path to it exists this list fails and the entry goes.
struct Unreachable {
    unit: &'static str,
    variant: &'static str,
    read: &'static str,
}

const UNREACHABLE: [Unreachable; 1] = [Unreachable {
    unit: "node",
    variant: "ChangeLineOverflow",
    read: "Changes::parse numbers lines from 1 over a list in memory and Changes::assemble expects lines 1 to n, so a line overflows only after 2^63 changes",
}];

/// The refusals of one unit's `coded!` table, read from its source and back through the table (ban 19: no atom holds the list).
fn own<R: std::fmt::Debug>(unit: &str, read: impl Fn(i64) -> Result<R, base::refusal::Refusal>, code: impl Fn(&R) -> &'static str) -> Result<Vec<R>, Failure> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(unit).join("src/refusal.rs");
    ban::table(&source, "Refusal", |text| Ok(read(base::code_number(text)?)?), code)
}

fn listed() -> Result<Vec<Coded>, Failure> {
    let mut all = Vec::new();
    all.extend(own("node", NodeRefusal::from_number, NodeRefusal::code)?.iter().map(|each| Coded { unit: "node", variant: format!("{each:?}"), code: each.code() }));
    all.extend(own("trigger", TriggerRefusal::from_number, TriggerRefusal::code)?.iter().map(|each| Coded { unit: "trigger", variant: format!("{each:?}"), code: each.code() }));
    all.extend(own("action", ActionRefusal::from_number, ActionRefusal::code)?.iter().map(|each| Coded { unit: "action", variant: format!("{each:?}"), code: each.code() }));
    Ok(all)
}

/// Every test source of the workspace but this file, one text for each file: `crates/*/tests` and `tests/*/tests`, comment lines
/// left out.
fn sources() -> Result<Vec<String>, Failure> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let own = here.join("tests/node/named.rs");
    let crates = here.parent().ok_or_else(|| Failure::missing("the crates folder", here))?;
    let root = crates.parent().ok_or_else(|| Failure::missing("the workspace root", crates))?;
    let mut text = Vec::new();
    for group in [crates, &root.join("tests")] {
        for member in fs::read_dir(group).map_err(|failed| Failure::file(group, failed))? {
            let tests = member.map_err(|failed| Failure::file(group, failed))?.path().join("tests");
            if tests.is_dir() {
                read_all(&tests, &own, &mut text)?;
            }
        }
    }
    Ok(text)
}

fn read_all(dir: &Path, own: &Path, text: &mut Vec<String>) -> Result<(), Failure> {
    for entry in fs::read_dir(dir).map_err(|failed| Failure::file(dir, failed))? {
        let path = entry.map_err(|failed| Failure::file(dir, failed))?.path();
        if path.is_dir() {
            read_all(&path, own, text)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") && path != own {
            let source = fs::read_to_string(&path).map_err(|failed| Failure::file(&path, failed))?;
            let code: Vec<&str> = source.lines().filter(|line| !line.trim_start().starts_with("//")).collect();
            text.push(code.join("\n"));
        }
    }
    Ok(())
}

/// Whether `text` holds `word` as a whole word: the character before and after it is no letter, digit or underscore.
fn names(text: &str, word: &str) -> bool {
    let whole = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    text.match_indices(word).any(|(at, found)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text.get(at..).and_then(|rest| rest.strip_prefix(found)).and_then(|tail| tail.chars().next());
        whole(before) && whole(after)
    })
}

#[test]
fn correct_every_coded_refusal_of_the_node_trigger_and_action_units_is_named_by_a_test() -> Result<(), Failure> {
    let text = sources()?;
    let all = listed()?;
    let mut missing = Vec::new();
    for coded in &all {
        let shared = all.iter().filter(|other| other.variant == coded.variant).count() > 1;
        let path = format!("{}::refusal", coded.unit);
        let by_code = text.iter().any(|file| names(file, coded.code));
        let by_variant = text.iter().any(|file| names(file, &coded.variant) && (!shared || file.contains(&path)));
        let excused = UNREACHABLE.iter().any(|dead| dead.unit == coded.unit && dead.variant == coded.variant);
        if !by_code && !by_variant && !excused {
            missing.push(format!("{} {} {}", coded.unit, coded.variant, coded.code));
        }
    }
    if missing.is_empty() { Ok(()) } else { Err(Failure::standing("the coded refusals no test names, so the check behind each can be deleted", &missing)) }
}

#[test]
fn correct_an_unreachable_refusal_is_listed_only_while_no_test_names_it() -> Result<(), Failure> {
    let text = sources()?;
    let all = listed()?;
    for dead in &UNREACHABLE {
        let coded = all
            .iter()
            .find(|each| each.unit == dead.unit && each.variant == dead.variant)
            .ok_or_else(|| Failure::missing("this entry of the unreachable list, to remove from it, among the coded refusals", &(dead.unit, dead.variant)))?;
        if text.iter().any(|file| names(file, coded.code) || names(file, &coded.variant)) {
            return Err(Failure::standing("the refusal a test names, so a path reaches it: remove it from the list", &[(dead.unit, dead.variant, dead.read)]));
        }
    }
    Ok(())
}
