//! The declarations' own checks (core-rules.md, bars 5 and 11 for a value that never touches a database): each parser refuses
//! what it must with its exact code beside a case it accepts, so a refusal cannot pass for the wrong reason. No kind is
//! declared here (founder-rulings.md#fact-and-unit: "no kinds in the core units"). A declaration row and an end row are made
//! only by the engine ("no direct row write. go through engine", founder-rulings.md#no-sql-and-strict-code), so which declarations stand, what an
//! end names and what a declaration allows are the engine's bars (`crates/engine/tests/bars/declared.rs`). No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`.

use base::id as measure;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal};
use base::id;
use base::refusal::Refusal as UnitRefusal;
pub(crate) use fixture::shared::letter;
use support::failure::Failure;
use support::row::want;


/// The declarations' own refusals, read from their `coded!` table in the source and back through it (ban 19: no list of
/// refusals is stored).
fn own() -> Result<Vec<Refusal>, Failure> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/declaration/refusal.rs");
    let read = |code: &str| -> Result<Refusal, Failure> {
        let number = base::code_number(code).map_err(|malformed| Failure::unequal("the code of a refusal", "JG and its number", &malformed))?;
        Ok(Refusal::from_number(number)?)
    };
    ban::table(&source, "Refusal", read, Refusal::code)
}

/// A refusal of a fact declaration: one of the declarations' own, passed up whole.
fn wanted_fact<T: std::fmt::Debug>(got: Result<T, FactRefusal>, want: Refusal, what: &str) -> Result<(), Failure> {
    match got {
        Err(FactRefusal::Declaration(found)) if found == want => Ok(()),
        other => Err(Failure::unrefused(&FactRefusal::Declaration(want), &other).within(what)),
    }
}

fn passes<T: std::fmt::Debug>(got: Result<T, FactRefusal>) -> Result<(), Failure> {
    Ok(got.map(|_made| ())?)
}

fn ok<T: std::fmt::Debug>(got: Result<T, Refusal>) -> Result<(), Failure> {
    Ok(got.map(|_made| ())?)
}

#[test]
fn correct_a_declaration_is_made_only_from_text_naming_issued_ids() -> Result<(), Failure> {
    let attribute = id::issue().to_string();
    passes(FactDeclaration::parse(&attribute, &StatedLimits::text(1, 12, letter()?)))?;
    wanted_fact(
        FactDeclaration::parse("not an id", &StatedLimits::text(1, 12, letter()?)),
        Refusal::Unit(UnitRefusal::IdMalformed),
        "an attribute that is no id",
    )?;
    ok(measure::parse(&attribute).map_err(Refusal::from))?;
    want("a measure that is no id", measure::parse("nope").map_err(Refusal::from), &Refusal::Unit(UnitRefusal::IdMalformed))
}

#[test]
fn correct_every_refusal_has_its_own_code_and_the_two_the_rule_names_are_exact() -> Result<(), Failure> {
    let codes: Vec<&str> = own()?.iter().map(Refusal::code).collect();
    let mut seen = codes.clone();
    seen.sort_unstable();
    seen.dedup();
    if seen.len() != codes.len() {
        return Err(Failure::unequal("the codes, each of one refusal", &seen, &codes));
    }
    if Refusal::AttributeNotDeclared.code() != "JG056" || Refusal::DeclarationInUse.code() != "JG057" {
        return Err(Failure::unequal("the codes of a fact outside the declarations and of an end in use", &("JG056", "JG057"), &(Refusal::AttributeNotDeclared.code(), Refusal::DeclarationInUse.code())));
    }
    Ok(())
}

/// The core has no kind (founder-rulings.md#fact-and-unit: "no kinds in the core units."): none of the declarations' refusals is
/// the cause of a kind, and the codes a kind had (JG061 unknown kind, JG062 kind declared twice, JG065 a loop of parents, JG067 a
/// unit with no kind row, JG069 other sides than its kind's) belong to no refusal now, so none is reissued under another cause.
#[test]
fn correct_the_core_has_no_kind_so_no_refusal_carries_a_code_a_kind_had() -> Result<(), Failure> {
    let kind_codes = ["JG061", "JG062", "JG065", "JG067", "JG069"];
    match own()?.iter().find(|refusal| kind_codes.contains(&refusal.code())) {
        None => Ok(()),
        Some(refusal) => Err(Failure::unequal("a refusal's code, none of those a kind had", &kind_codes, refusal.code()).within(refusal)),
    }
}

#[test]
fn correct_the_measure_refusals_have_the_codes_jg068_jg070_and_jg071() -> Result<(), Failure> {
    let codes = [
        (Refusal::MeasureNotDeclared, "JG068"),
        (Refusal::MeasureDeclarationInUse, "JG070"),
        (Refusal::MeasureAlreadyDeclared, "JG071"),
    ];
    match codes.iter().find(|(refusal, code)| refusal.code() != *code) {
        None => Ok(()),
        Some((refusal, code)) => Err(Failure::unequal("the refusal's code", *code, refusal.code()).within(refusal)),
    }
}

