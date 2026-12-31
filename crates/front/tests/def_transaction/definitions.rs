//! The money of the definitions file read into the engine's own bodies: an account kind's sides and measures, a transaction kind's effects,
//! and every refusal on the line and the field the file names.

use base::id;
use engine::kind_rules::kinds::{Held, HeldKind};
use contract::definitions::{Compiled, Definitions, Fault, Refused};
use contract::names::Names;
use record::value::Permit;
use serde_json::{Value, json};
use support::failure::Failure;
use unit::records::Valued;
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Class;
use unit::transactions::Effect;

/// The limits of a text of up to forty letters, of the values `choices` names.
fn text_limits(choices: &[&str]) -> Value {
    json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": {"only": choices}})
}

/// A fact as the file writes it.
fn fact(name: &str, required: bool, limits: &Value) -> Value {
    json!({"name": name, "sensitive": false, "required": required, "limits": limits})
}

/// A kind as the file writes it: its parts in the order a developer writes them, each on its own line, the name first.
pub(crate) struct Kind {
    parts: Vec<(String, Value)>,
}

impl Kind {
    /// A kind of `atom` named `name`, with a state of two values, the steps between them and two facts.
    pub(crate) fn of(name: &str, atom: &str) -> Self {
        let parts = [
            ("name", json!(name)),
            ("atom", json!(atom)),
            ("access", json!("open")),
            ("state", json!("status")),
            ("first", json!("open")),
            ("steps", json!([{"from": "open", "to": "frozen"}, {"from": "frozen", "to": "open"}])),
            ("facts", json!([fact("status", true, &text_limits(&["open", "frozen"])), fact("memo", false, &text_limits(&["rent", "salary"]))])),
        ];
        Self { parts: parts.into_iter().map(|(part, value)| (String::from(part), value)).collect() }
    }

    /// The kind with the part `part` written after the others.
    pub(crate) fn with(mut self, part: &str, value: Value) -> Self {
        self.parts.push((String::from(part), value));
        self
    }

    /// The kind with the value an account kind writes: its two sides and its measures.
    pub(crate) fn valued(self, owe: bool, hold: bool, measures: &[&str]) -> Self {
        self.with("value", json!({"owe": owe, "hold": hold, "measures": measures}))
    }

    /// The kind's lines.
    fn text(&self) -> String {
        let lines: Vec<String> = self.parts.iter().map(|(part, value)| format!("      \"{part}\": {value}")).collect();
        format!("    {{\n{}\n    }}", lines.join(",\n"))
    }
}

/// The file of `kinds`, over many lines so a refusal's line is told apart.
pub(crate) fn file(kinds: &[Kind]) -> String {
    let each: Vec<String> = kinds.iter().map(Kind::text).collect();
    format!("{{\n  \"kinds\": [\n{}\n  ]\n}}\n", each.join(",\n"))
}

/// The kinds of a small bank: a customer's account that holds won and dollars, a source that may owe in both, an account that holds won
/// only, a kind that holds no value, and the entry a transaction is of.
pub(crate) fn bank() -> String {
    file(&[
        Kind::of("Account", "entity").valued(false, true, &["KRW", "USD"]),
        Kind::of("Source", "entity").valued(true, false, &["KRW", "USD"]),
        Kind::of("WonOnly", "entity").valued(false, true, &["KRW"]),
        Kind::of("Plain", "entity"),
        Kind::of("Entry", "transaction").with("effects", json!(["value"])),
    ])
}

/// The compiled definitions of `text` for the project `names` names.
fn compiled(text: &str, names: &Names) -> Result<Compiled, Failure> {
    Definitions::parse(text).map_err(|refused| Failure::from(refused).within("parse"))?.compile(names, text).map_err(|refused| Failure::from(refused).within("compile"))
}

/// The refusal of the parse of `text`.
fn refused_parse(text: &str) -> Result<Refused, Failure> {
    match Definitions::parse(text) {
        Ok(_parsed) => Err(Failure::missing("refusal of the parse", text)),
        Err(refused) => Ok(refused),
    }
}

/// The refusal of the compile of `text`, which parses.
fn refused_compile(text: &str) -> Result<Refused, Failure> {
    let parsed = Definitions::parse(text)?;
    match parsed.compile(&Names::of(id::issue()), text) {
        Ok(_compiled) => Err(Failure::missing("refusal of the compile", text)),
        Err(refused) => Ok(refused),
    }
}

/// The line of the text that holds `needle`, counted from 1.
fn line_of(text: &str, needle: &str) -> Result<usize, Failure> {
    let at = text.lines().position(|line| line.contains(needle)).ok_or_else(|| Failure::missing("line of the needle", text).within(needle))?;
    at.checked_add(1).ok_or_else(|| Failure::overflow("a line's number"))
}

/// The refusal is `fault`, with its code, on `line`, naming `field`.
fn want(refused: &Refused, fault: Fault, code: &str, line: usize, field: &str) -> Result<(), Failure> {
    if refused.fault() == fault && refused.code() == code && refused.line() == line && refused.field() == field {
        Ok(())
    } else {
        Err(Failure::unequal("the fault, its code, its line and its field", &(fault, code, line, field), refused))
    }
}

/// The kind version the compiled kind named `name` holds, read back by its class's own body.
fn held(compiled: &Compiled, name: &str) -> Result<Held, Failure> {
    let kind = compiled.kinds().iter().find(|each| each.name() == name).ok_or_else(|| Failure::missing("kind", name))?;
    Ok(Held::stored(kind.class().number(), kind.name(), 1, kind.body())?)
}

/// An account kind reads back as an entity that declares the value the file wrote: its measures are the ids the project's naming gives the
/// currencies, its sides the file's, and a kind that writes no value declares none.
#[test]
fn correct_an_account_kind_reads_back_with_its_sides_and_measures() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let made = compiled(&bank(), &names)?;
    let (won, dollar) = (names.measure("KRW")?, names.measure("USD")?);
    match held(&made, "Account")? {
        Held::Entity(version) => {
            let body = version.body();
            let sides = body.sides();
            if !body.measured(won) || !body.measured(dollar) || sides.owe() != &Permit::Refused || sides.hold() != &Permit::Allowed {
                return Err(Failure::unequal("an account", "one that holds KRW and USD, may not owe, may hold", body));
            }
        }
        Held::Agent(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => return Err(Failure::missing("entity", "Account")),
    }
    match held(&made, "Source")? {
        Held::Entity(version) if version.body().sides().owe() == &Permit::Allowed && version.body().sides().hold() == &Permit::Refused => {}
        Held::Entity(_) | Held::Agent(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => return Err(Failure::missing("entity that may owe and may not hold", "Source")),
    }
    match held(&made, "WonOnly")? {
        Held::Entity(version) if version.body().measured(won) && !version.body().measured(dollar) => {}
        Held::Entity(_) | Held::Agent(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => return Err(Failure::missing("entity that holds won only", "WonOnly")),
    }
    match held(&made, "Plain")? {
        Held::Entity(version) if *version.body().value() == Valued::Undeclared => Ok(()),
        Held::Entity(_) | Held::Agent(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Err(Failure::missing("entity that declares no value", "Plain")),
    }
}

/// The measures the file names are each once, in the order the file first names them, and each kind lists the ids of its own.
#[test]
fn correct_the_measures_of_the_file_are_each_once_and_each_kind_lists_its_own() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let made = compiled(&bank(), &names)?;
    let listed: Vec<&str> = made.measures().iter().map(|(_measure, name)| name.as_str()).collect();
    if listed != ["KRW", "USD"] {
        return Err(Failure::unequal("the measures, once each", &["KRW", "USD"], &listed));
    }
    for (measure, name) in made.measures() {
        if *measure != names.measure(name)? {
            return Err(Failure::unequal("the project's id of a measure", &names.measure(name)?, measure).within(name));
        }
    }
    let own: Vec<(&str, usize)> = made.kinds().iter().map(|each| (each.name(), each.measures().len())).collect();
    if own != [("Account", 2), ("Source", 2), ("WonOnly", 1), ("Plain", 0), ("Entry", 0)] {
        return Err(Failure::unequal("each kind's measures, counted", &[("Account", 2), ("Source", 2), ("WonOnly", 1), ("Plain", 0), ("Entry", 0)], &own));
    }
    Ok(())
}

/// A currency's name is the project's alone: the same name in one project is one id, in another project another, and a fact of the same
/// letters is never the measure.
#[test]
fn deterministic_a_measure_is_one_id_in_a_project_and_never_a_fact() -> Result<(), Failure> {
    let (one, other) = (Names::of(id::issue()), Names::of(id::issue()));
    let again = one.measure("KRW")? == one.measure("KRW")?;
    let apart = one.measure("KRW")? != other.measure("KRW")?;
    let never_fact = one.measure("KRW")? != one.attribute("krw")?;
    if !(again && apart && never_fact) {
        return Err(Failure::unequal("one id a project, another in another, never a fact's", &(true, true, true), &(again, apart, never_fact)));
    }
    // The vectors the SDKs hold (sdk/python/tests/test_money.py, sdk/typescript/test/money.test.ts): the front's ids are theirs.
    let project = id::parse("01950000-0000-7000-8000-000000000a11")?;
    let vectors = [("KRW", "00000000-0000-7d15-90ab-633aa7c2a891"), ("USD", "00000000-0000-7299-810f-5d52022ccda7")];
    for (name, want) in vectors {
        let got = Names::of(project).measure(name)?;
        if got.to_string() != want {
            return Err(Failure::unequal("the id of a measure", want, &got).within(name));
        }
    }
    Ok(())
}

/// A transaction kind reads back through the transaction unit's own door: the effects the file wrote, and the facts it may state but its
/// state.
#[test]
fn correct_a_transaction_kind_reads_back_with_its_effects_and_facts() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let made = compiled(&bank(), &names)?;
    let entry = made.kinds().iter().find(|each| each.name() == "Entry").ok_or_else(|| Failure::missing("kind", "Entry"))?;
    if entry.class() != Class::Transaction {
        return Err(Failure::unequal("the class of Entry", &Class::Transaction, &entry.class()));
    }
    let kind = held(&made, "Entry")?;
    match &kind {
        Held::Transaction(version) => {
            let body = version.body();
            let (memo, status) = (names.attribute("memo")?, names.attribute("status")?);
            let stated = kind.named_attributes();
            if !body.allows(&Effect::Value) || body.allows(&Effect::Fact) || body.allows(&Effect::Membership) || !stated.contains(&memo) || stated.contains(&status) {
                return Err(Failure::unequal("the transaction kind", "value alone allowed and the memo stated, not the state", body));
            }
            Ok(())
        }
        Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Operation(_) | Held::Trigger(_) => Err(Failure::missing("transaction kind", "Entry")),
    }
}

/// A transaction kind with no effects written, an entity that writes effects, and a transaction that writes value are each refused
/// `ShapeWrong` (JG1541) on the kind's field, at the line of the field where the kind writes it, at the kind's name where it writes none.
#[test]
fn correct_a_part_of_another_atom_is_refused_on_its_field() -> Result<(), Failure> {
    let missing = file(&[Kind::of("Entry", "transaction")]);
    want(&refused_parse(&missing)?, Fault::ShapeWrong, "JG1541", line_of(&missing, "\"Entry\"")?, "kinds.Entry.effects")?;
    let misplaced = file(&[Kind::of("Account", "entity").with("effects", json!(["value"]))]);
    want(&refused_parse(&misplaced)?, Fault::ShapeWrong, "JG1541", line_of(&misplaced, "\"effects\"")?, "kinds.Account.effects")?;
    let valued = file(&[Kind::of("Entry", "transaction").with("effects", json!(["fact"])).valued(false, true, &["KRW"])]);
    want(&refused_parse(&valued)?, Fault::ShapeWrong, "JG1541", line_of(&valued, "\"value\"")?, "kinds.Entry.value")
}

/// A currency written in lowercase is refused `MeasureNameMalformed` (JG1557), on the kind's value.
#[test]
fn correct_a_currency_named_in_lowercase_is_refused() -> Result<(), Failure> {
    let text = file(&[Kind::of("Account", "entity").valued(false, true, &["krw"])]);
    want(&refused_compile(&text)?, Fault::MeasureNameMalformed, "JG1557", line_of(&text, "\"value\"")?, "kinds.Account.value")
}

/// Measures that the kind's sides cannot hold, a measure named twice, and a transaction kind that allows nothing are each the kind unit's
/// own refusal, passed whole.
#[test]
fn correct_the_kind_unit_refuses_what_its_sides_cannot_hold() -> Result<(), Failure> {
    for (text, want) in [
        (file(&[Kind::of("Account", "entity").valued(false, false, &["KRW"])]), KindRefusal::Unsatisfiable),
        (file(&[Kind::of("Account", "entity").valued(false, true, &[])]), KindRefusal::Unsatisfiable),
        (file(&[Kind::of("Account", "entity").valued(false, true, &["KRW", "KRW"])]), KindRefusal::MeasureRepeated),
        (file(&[Kind::of("Entry", "transaction").with("effects", json!([]))]), KindRefusal::EffectsNone),
    ] {
        let refused = refused_compile(&text)?;
        if refused.fault() != Fault::Kind(want.clone()) {
            return Err(Failure::unequal("the kind unit's refusal", &want, &refused));
        }
    }
    Ok(())
}

/// A value that names a part the file does not take is refused `ShapeWrong`: no field is guessed.
#[test]
fn correct_a_value_with_a_part_the_file_does_not_take_is_refused() -> Result<(), Failure> {
    let text = file(&[Kind::of("Account", "entity").with("value", json!({"owe": false, "hold": true, "measures": ["KRW"], "rate": 2_i64}))]);
    let refused = refused_parse(&text)?;
    if refused.fault() == Fault::ShapeWrong { Ok(()) } else { Err(Failure::unequal("the fault", &Fault::ShapeWrong, &refused)) }
}
