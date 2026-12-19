//! Gate 7 item 22 (docs/design-gates.md, "Every kind refusal has one code, unique across the engine"): every refusal of every
//! kind table, each read from its `coded!` table in the source and back through the table's own `from_number` (`ban::table`;
//! ban 19: no list of refusals is stored), and no code given to two of them. The tables: the unit kinds' (crates/unit), the
//! operators' the kinds' rules judge with, the engine's kind rules, trigger kinds, declarations, grant scope, reads and held
//! causes. A refusal passed up whole shows its own table's code, so it is counted once, in its own table. No assert macro
//! (clippy.toml): the test returns `Result<(), String>`.

use std::fmt::Debug;
use std::path::Path;

/// Every refusal of the table `table` in `file` (from this crate's root), each as `Table::Variant` and its code.
fn codes<R: Debug>(file: &str, table: &str, read: impl Fn(i64) -> Result<R, base::refusal::Refusal>, code: impl Fn(&R) -> &'static str) -> Result<Vec<(String, &'static str)>, String> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let read_back = ban::table(&source, table, |text| base::code_number(text).map_err(|malformed| format!("{malformed:?}")).and_then(|number| read(number).map_err(|refused| format!("{refused:?}"))), &code)?;
    Ok(read_back.iter().map(|refusal| (format!("{file} {table}::{refusal:?}"), code(refusal))).collect())
}

/// One code and every refusal that has it, when two or more do.
fn shared(group: &[(String, &'static str)]) -> Option<String> {
    match group {
        [] | [_] => None,
        [(first, code), rest @ ..] => Some(format!("{code}: {first}, {}", rest.iter().map(|(refusal, _code)| refusal.as_str()).collect::<Vec<&str>>().join(", "))),
    }
}

#[test]
fn correct_every_kind_refusal_has_one_code_unique_across_the_engine() -> Result<(), String> {
    let mut all = codes("../unit/src/refusal.rs", "Refusal", unit::refusal::Refusal::from_number, unit::refusal::Refusal::code)?;
    // Unbound's three codes (JG1281 to JG1283) moved into the unit refusal table above, read with it.
    all.extend(codes("../unit/src/mods.rs", "ModRefusal", unit::mods::ModRefusal::from_number, unit::mods::ModRefusal::code)?);
    all.extend(codes("../operators/src/refusal.rs", "Refusal", operators::refusal::Refusal::from_number, operators::refusal::Refusal::code)?);
    all.extend(codes("src/kind_rules/refusal.rs", "Rule", engine::kind_rules::refusal::Rule::from_number, engine::kind_rules::refusal::Rule::code)?);
    all.extend(codes("src/timed/refusal.rs", "Refusal", engine::timed::refusal::Refusal::from_number, engine::timed::refusal::Refusal::code)?);
    all.extend(codes("src/declaration/refusal.rs", "Refusal", engine::declaration::refusal::Refusal::from_number, engine::declaration::refusal::Refusal::code)?);
    all.extend(codes("src/declaration/refusal.rs", "FactRefusal", engine::declaration::refusal::FactRefusal::from_number, engine::declaration::refusal::FactRefusal::code)?);
    all.extend(codes("src/grant/refusal.rs", "ScopeRefusal", engine::grant::refusal::ScopeRefusal::from_number, engine::grant::refusal::ScopeRefusal::code)?);
    all.extend(codes("src/command/refusal.rs", "ReadRefusal", engine::command::refusal::ReadRefusal::from_number, engine::command::refusal::ReadRefusal::code)?);
    all.extend(codes("src/cause.rs", "Held", engine::cause::Held::from_number, engine::cause::Held::code)?);
    all.sort_by_key(|(_refusal, code)| *code);
    let groups: Vec<&[(String, &'static str)]> = all.chunk_by(|one, next| one.1 == next.1).collect();
    let sharing: Vec<String> = groups.iter().copied().filter_map(shared).collect();
    if sharing.is_empty() {
        println!("{} kind refusals in 11 tables, {} codes, none shared", all.len(), groups.len());
        Ok(())
    } else {
        Err(format!("{} code(s) shared by two refusals or more:\n{}", sharing.len(), sharing.join("\n")))
    }
}
