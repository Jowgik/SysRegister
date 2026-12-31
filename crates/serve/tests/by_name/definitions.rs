//! The definitions file (step 1): every case the kind bodies take is read into the engine's own body and fact declaration, and every
//! refusal is its own fault on the line and field the file names.

use base::fact::FactType;
use base::id;
use engine::declaration::refusal::FactRefusal;
use engine::kind_rules::kinds::{Held, HeldKind, HeldState};
use contract::definitions::{Compiled, Declared, Definitions, Fault, Refused};
use contract::names::Names;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::failure::Failure;
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Class;

/// A fact as the file writes it, on one line.
pub(crate) fn fact(name: &str, sensitive: bool, required: bool, limits: &Value) -> String {
    json!({"name": name, "sensitive": sensitive, "required": required, "limits": limits}).to_string()
}

/// The limits of a text of up to forty letters and spaces, of any value or of the values `choices` names.
pub(crate) fn text_limits(choices: &Value) -> Value {
    json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": choices})
}

/// A kind as the file writes it, each part its own line, the name first as a developer writes it.
pub(crate) struct Kind {
    pub(crate) name: String,
    pub(crate) atom: String,
    pub(crate) access: String,
    pub(crate) state: String,
    pub(crate) first: String,
    pub(crate) steps: String,
    pub(crate) facts: Vec<String>,
}

impl Kind {
    /// An entity kind named `name` with a state of two values, steps between them and a title.
    pub(crate) fn note(name: &str) -> Self {
        Self {
            name: String::from(name),
            atom: String::from("entity"),
            access: String::from("open"),
            state: String::from("status"),
            first: String::from("draft"),
            steps: String::from(r#"[{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}]"#),
            facts: vec![fact("status", false, true, &text_limits(&json!({"only": ["draft", "published"]}))), fact("title", false, true, &text_limits(&json!("any")))],
        }
    }

    /// The kind's lines.
    fn text(&self) -> String {
        let facts: Vec<String> = self.facts.iter().map(|each| format!("        {each}")).collect();
        format!(
            "    {{\n      \"name\": \"{}\",\n      \"atom\": \"{}\",\n      \"access\": \"{}\",\n      \"state\": \"{}\",\n      \"first\": \"{}\",\n      \"steps\": {},\n      \"facts\": [\n{}\n      ]\n    }}",
            self.name,
            self.atom,
            self.access,
            self.state,
            self.first,
            self.steps,
            facts.join(",\n")
        )
    }
}

/// The file of `kinds`, over many lines so a refusal's line is told apart.
pub(crate) fn file(kinds: &[Kind]) -> String {
    let each: Vec<String> = kinds.iter().map(Kind::text).collect();
    format!("{{\n  \"kinds\": [\n{}\n  ]\n}}\n", each.join(",\n"))
}

/// The compiled definitions of `text` for the project `names` names.
pub(crate) fn compiled(text: &str, names: &Names) -> Result<Compiled, Failure> {
    Definitions::parse(text).map_err(|refused| Failure::from(refused).within("the parse"))?.compile(names, text).map_err(|refused| Failure::from(refused).within("the compile"))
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
    let parsed = Definitions::parse(text).map_err(|refused| Failure::from(refused).within("the parse"))?;
    match parsed.compile(&Names::of(id::issue()), text) {
        Ok(compiled) => Err(Failure::missing("refusal of the compile", &compiled)),
        Err(refused) => Ok(refused),
    }
}

/// The line of the text that holds `needle`, its `nth` occurrence from 0, counted from 1.
fn line_of(text: &str, needle: &str, nth: usize) -> Result<usize, Failure> {
    let at = text.lines().enumerate().filter(|(_number, line)| line.contains(needle)).nth(nth).map(|(number, _line)| number).ok_or_else(|| Failure::missing("line of this occurrence", text).within(&(needle, nth)))?;
    at.checked_add(1).ok_or_else(|| Failure::overflow("the number of a line"))
}

/// The refusal is `fault`, on the line of the `nth` occurrence of `needle`, and names `field`.
fn want(refused: &Refused, fault: Fault, text: &str, needle: &str, nth: usize, field: &str) -> Result<(), Failure> {
    let line = line_of(text, needle, nth)?;
    if refused.fault() == fault && refused.line() == line && refused.field() == field {
        Ok(())
    } else {
        Err(Failure::unequal("the fault, its line and its field", &(fault, line, field), refused))
    }
}

/// The kind version the compiled kind `at` holds, read back by its class's own body.
fn held(compiled: &Compiled, at: usize) -> Result<Held, Failure> {
    let kind = compiled.kinds().get(at).ok_or_else(|| Failure::missing("kind at this place", compiled).within(&at))?;
    Ok(Held::stored(kind.class().number(), kind.name(), 1, kind.body())?)
}

/// A kind with a fact of every type the declaration unit takes.
fn every_type() -> String {
    let mut kind = Kind::note("Product");
    kind.facts = vec![
        fact("status", false, true, &text_limits(&json!({"only": ["draft", "published"]}))),
        fact("published_at", false, false, &json!({"type": "time", "earliest": 0_i64, "latest": 4_102_444_800_000_000_i64})),
        fact("price", false, false, &json!({"type": "amount", "least": 0_i64, "most": 100_000_000_i64})),
        fact("featured", false, false, &json!({"type": "yes_no", "low": 0_i64, "high": 1_i64})),
        fact("contact", true, false, &json!({"type": "text", "shortest": 3_i64, "longest": 80_i64, "format": ["letter", "digit", "punctuation"], "choices": "any"})),
        fact("cover", false, false, &json!({"type": "bytes", "shortest": 0_i64, "longest": 64_i64})),
        fact("stock", false, false, &json!({"type": "number", "least": 0_i64, "most": 1000_i64})),
        fact("weight", false, false, &json!({"type": "decimal", "scale": 2_i64, "least": 0_i64, "most": 1_000_000_i64})),
    ];
    file(&[kind])
}

/// The attribute the project `names` gives `name`.
fn attribute(names: &Names, name: &str) -> Result<id::Uuid, Failure> {
    Ok(names.attribute(name)?)
}

/// Every fact type is read into the declaration unit's own declaration of the fact type, each attribute the project's naming of its name.
#[test]
fn correct_every_fact_type_is_read_into_its_declaration() -> Result<(), Failure> {
    let text = every_type();
    let names = Names::of(id::issue());
    let made = compiled(&text, &names)?;
    let want = [
        ("status", FactType::Text),
        ("published_at", FactType::Time),
        ("price", FactType::Amount),
        ("featured", FactType::YesNo),
        ("contact", FactType::Text),
        ("cover", FactType::Bytes),
        ("stock", FactType::Number),
        ("weight", FactType::Decimal),
    ];
    if made.declarations().len() != want.len() {
        return Err(Failure::unequal("the count of declarations", &want.len(), &made.declarations().len()));
    }
    for ((name, fact_type), declaration) in want.iter().zip(made.declarations()) {
        let wanted = attribute(&names, name)?;
        if declaration.attribute() != wanted || declaration.limits().fact_type() != *fact_type {
            return Err(Failure::unequal("the declaration's attribute and its type", &(wanted, fact_type), declaration).within(name));
        }
    }
    Ok(())
}

/// The body of an entity kind reads back by its class as the kind the file wrote: its attributes the names' ids, its marks the file's,
/// its first state and its steps.
#[test]
fn correct_an_entity_kind_reads_back_as_the_file_wrote_it() -> Result<(), Failure> {
    let text = every_type();
    let names = Names::of(id::issue());
    let made = compiled(&text, &names)?;
    let kind = made.kinds().first().ok_or_else(|| Failure::missing("kind", &made))?;
    if kind.class() != Class::Entity || kind.name() != "Product" {
        return Err(Failure::unequal("the kind's class and its name", &(Class::Entity, "Product"), kind));
    }
    let held = held(&made, 0)?;
    let wanted: BTreeSet<_> = kind.facts().iter().map(|name| attribute(&names, name)).collect::<Result<_, _>>()?;
    let listed: BTreeSet<_> = held.named_attributes().into_iter().collect();
    if listed != wanted {
        return Err(Failure::unequal("the kind's attributes", &wanted, &listed));
    }
    let (contact, price) = (attribute(&names, "contact")?, attribute(&names, "price")?);
    if held.mark(contact) != Some(Sensitivity::Sensitive) || held.mark(price) != Some(Sensitivity::NotSensitive) {
        return Err(Failure::unequal("the marks of contact and price", &(Some(Sensitivity::Sensitive), Some(Sensitivity::NotSensitive)), &(held.mark(contact), held.mark(price))));
    }
    let (state, first) = held.start()?;
    let status = attribute(&names, "status")?;
    if state != status || first != "draft" {
        return Err(Failure::unequal("the state's attribute and the first state", &(status, "draft"), &(state, first)));
    }
    held.step("draft", "published").map_err(|rule| Failure::from(rule).within("a step the file names"))?;
    held.step("published", "draft").map_err(|rule| Failure::from(rule).within("a step the file names"))?;
    match held.step("draft", "archived") {
        Err(_refused) => Ok(()),
        Ok(()) => Err(Failure::missing("refusal of a step the file does not name", &("draft", "archived"))),
    }
}

/// The agent atom makes a body of the agent class, and the access the file states is the kind's.
#[test]
fn correct_an_agent_kind_and_a_closed_access_are_read() -> Result<(), Failure> {
    let mut agent = Kind::note("Member");
    agent.atom = String::from("agent");
    agent.access = String::from("closed");
    let made = compiled(&file(&[agent]), &Names::of(id::issue()))?;
    if made.kinds().first().map(Declared::class) != Some(Class::Agent) {
        return Err(Failure::unequal("the kind's class", &Class::Agent, &made));
    }
    match held(&made, 0)?.primitive() {
        Err(_closed) => Ok(()),
        Ok(()) => Err(Failure::missing("refusal of a primitive act by a closed kind", &made)),
    }
}

/// A fact two kinds name with one definition is declared once, and each kind lists it.
#[test]
fn correct_a_fact_two_kinds_share_is_declared_once() -> Result<(), Failure> {
    let made = compiled(&file(&[Kind::note("Note"), Kind::note("Memo")]), &Names::of(id::issue()))?;
    if made.kinds().len() != 2 || made.declarations().len() != 2 {
        return Err(Failure::unequal("the count of kinds and of declarations", &(2, 2), &made));
    }
    Ok(())
}

/// The same text for the same project gives the same declarations and bodies, and another project gives other attributes.
#[test]
fn correct_the_same_file_makes_the_same_ids_and_another_project_makes_others() -> Result<(), Failure> {
    let text = file(&[Kind::note("Note")]);
    let project = id::issue();
    let (first, second) = (compiled(&text, &Names::of(project))?, compiled(&text, &Names::of(project))?);
    let other = compiled(&text, &Names::of(id::issue()))?;
    if first != second {
        return Err(Failure::unequal("the second result of one project and one file", &first, &second));
    }
    if first.declarations() == other.declarations() {
        return Err(Failure::standing("an attribute two projects both made", other.declarations()));
    }
    Ok(())
}

/// A text that is not JSON is `NotJson` on the line the reader stopped at.
#[test]
fn correct_a_text_that_is_not_json_is_refused_on_its_line() -> Result<(), Failure> {
    let refused = refused_parse("{\n  \"kinds\": [\n")?;
    if refused.fault() != Fault::NotJson || refused.line() != 3 {
        return Err(Failure::unequal("the fault and its line", &(Fault::NotJson, 3), &refused));
    }
    Ok(())
}

/// A field the file does not take, a field it needs that is missing, a word no field takes and a value of another type are each
/// `ShapeWrong`, the field named by the reader's words, on a line of the kind.
#[test]
fn correct_a_text_that_is_not_the_files_shape_is_refused_naming_the_field() -> Result<(), Failure> {
    let plain = file(&[Kind::note("Note")]);
    let unknown = plain.replace("\"access\": \"open\",", "\"access\": \"open\", \"colour\": \"red\",");
    let missing = plain.replace("      \"first\": \"draft\",\n", "");
    let word = plain.replace("\"atom\": \"entity\"", "\"atom\": \"widget\"");
    let typed = plain.replace("\"steps\": [{\"from\": \"draft\", \"to\": \"published\"}, {\"from\": \"published\", \"to\": \"draft\"}]", "\"steps\": \"none\"");
    for (text, field) in [(&unknown, "colour"), (&missing, "first"), (&word, "widget"), (&typed, "steps")] {
        let refused = refused_parse(text)?;
        if refused.fault() != Fault::ShapeWrong || !refused.field().contains(field) || refused.line() < 2 {
            return Err(Failure::unequal("the fault and the field it names, past line 1", &(Fault::ShapeWrong, field), &refused));
        }
    }
    Ok(())
}

/// A fact's limits take the parts their type takes and no other: an amount with a format is refused.
#[test]
fn correct_limits_of_another_type_are_refused() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.facts.push(fact("price", false, false, &json!({"type": "amount", "least": 0_i64, "most": 5_i64, "format": ["digit"]})));
    let refused = refused_parse(&file(&[kind]))?;
    if refused.fault() != Fault::ShapeWrong || !refused.field().contains("format") {
        return Err(Failure::unequal("the fault and the field it names", &(Fault::ShapeWrong, "format"), &refused));
    }
    Ok(())
}

/// A file with no kind is `KindsEmpty`.
#[test]
fn correct_a_file_with_no_kind_is_refused() -> Result<(), Failure> {
    let text = file(&[]);
    want(&refused_parse(&text)?, Fault::KindsEmpty, &text, "\"kinds\"", 0, "kinds")
}

/// A kind named twice is `KindRepeated` at the repeat.
#[test]
fn correct_a_kind_named_twice_is_refused_at_its_repeat() -> Result<(), Failure> {
    let text = file(&[Kind::note("Note"), Kind::note("Note")]);
    want(&refused_parse(&text)?, Fault::KindRepeated, &text, "\"name\": \"Note\"", 1, "kinds.Note")
}

/// A fact a kind names twice is `FactRepeated` at the repeat.
#[test]
fn correct_a_fact_named_twice_in_a_kind_is_refused_at_its_repeat() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.facts.push(fact("title", false, true, &text_limits(&json!("any"))));
    let text = file(&[kind]);
    want(&refused_parse(&text)?, Fault::FactRepeated, &text, "\"name\":\"title\"", 1, "kinds.Note.facts.title")
}

/// A state that names a fact the kind does not list is `StateFactMissing`.
#[test]
fn correct_a_state_that_is_no_listed_fact_is_refused() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.state = String::from("phase");
    let text = file(&[kind]);
    want(&refused_parse(&text)?, Fault::StateFactMissing, &text, "\"state\": \"phase\"", 0, "kinds.Note.state")
}

/// A state that names a fact that is not a text is `StateFactNotText`.
#[test]
fn correct_a_state_that_is_no_text_fact_is_refused() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.facts = vec![fact("status", false, true, &json!({"type": "number", "least": 0_i64, "most": 9_i64}))];
    let text = file(&[kind]);
    want(&refused_parse(&text)?, Fault::StateFactNotText, &text, "\"state\": \"status\"", 0, "kinds.Note.state")
}

/// A fact two kinds name with different limits is `FactConflict` at the second kind.
#[test]
fn correct_a_fact_two_kinds_define_differently_is_refused() -> Result<(), Failure> {
    let mut other = Kind::note("Memo");
    other.facts = vec![
        fact("status", false, true, &text_limits(&json!({"only": ["draft", "published"]}))),
        fact("title", false, true, &json!({"type": "text", "shortest": 1_i64, "longest": 99_i64, "format": ["letter"], "choices": "any"})),
    ];
    let text = file(&[Kind::note("Note"), other]);
    want(&refused_parse(&text)?, Fault::FactConflict, &text, "\"name\":\"title\"", 1, "kinds.Memo.facts.title")
}

/// Every atom the file names is built by it: membership, operation and transaction since the join (founder, 2026-11-28: "yes to
/// three"), the trigger with them. A trigger kind that writes no trigger part is refused `ShapeWrong`, naming the part.
#[test]
fn correct_a_trigger_kind_without_its_part_is_refused_naming_it() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.atom = String::from("trigger");
    let text = file(&[kind]);
    want(&refused_compile(&text)?, Fault::ShapeWrong, &text, "\"atom\": \"trigger\"", 0, "kinds.Note.trigger")
}

/// A fact name that is not lowercase letters, digits and underscores is `FactNameMalformed`, naming the fact.
#[test]
fn correct_a_malformed_fact_name_is_refused() -> Result<(), Failure> {
    for bad in ["Title", "9lives", "has space", "", "a-b"] {
        let mut kind = Kind::note("Note");
        kind.facts.push(fact(bad, false, false, &text_limits(&json!("any"))));
        let refused = refused_compile(&file(&[kind]))?;
        let field = format!("kinds.Note.{bad}");
        if refused.fault() != Fault::FactNameMalformed || refused.field() != field {
            return Err(Failure::unequal("the fault and its field", &(Fault::FactNameMalformed, &field), &refused));
        }
    }
    Ok(())
}

/// A step from a state the kind does not name is the kind unit's `StateUnknown`, passed whole with its code.
#[test]
fn correct_a_step_from_an_unknown_state_is_the_kind_units_refusal() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.steps = String::from(r#"[{"from": "nowhere", "to": "published"}]"#);
    let refused = refused_compile(&file(&[kind]))?;
    if refused.fault() != Fault::Kind(KindRefusal::StateUnknown) || refused.code() != KindRefusal::StateUnknown.code() {
        return Err(Failure::unequal("the kind unit's fault and its code", &(KindRefusal::StateUnknown, KindRefusal::StateUnknown.code()), &refused));
    }
    Ok(())
}

/// A step named twice is the kind unit's `StepRepeated`.
#[test]
fn correct_a_step_named_twice_is_the_kind_units_refusal() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.steps = String::from(r#"[{"from": "draft", "to": "published"}, {"from": "draft", "to": "published"}]"#);
    let refused = refused_compile(&file(&[kind]))?;
    if refused.fault() != Fault::Kind(KindRefusal::StepRepeated) {
        return Err(Failure::unequal("the fault", &Fault::Kind(KindRefusal::StepRepeated), &refused));
    }
    Ok(())
}

/// Limits the declaration unit refuses are its own refusal passed whole: a span reversed is `LimitsReversed`, naming the fact.
#[test]
fn correct_limits_the_declaration_unit_refuses_are_passed_whole() -> Result<(), Failure> {
    let mut kind = Kind::note("Note");
    kind.facts.push(fact("price", false, false, &json!({"type": "amount", "least": 9_i64, "most": 1_i64})));
    let refused = refused_compile(&file(&[kind]))?;
    if refused.fault() != Fault::Fact(FactRefusal::LimitsReversed) || refused.field() != "kinds.Note.price" {
        return Err(Failure::unequal("the fault and its field", &(Fault::Fact(FactRefusal::LimitsReversed), "kinds.Note.price"), &refused));
    }
    Ok(())
}

/// Every fault has its own code, and a refusal of a unit below shows that unit's code.
#[test]
fn correct_each_fault_shows_its_own_code() -> Result<(), Failure> {
    let codes: BTreeSet<&str> = [
        Fault::NotJson,
        Fault::ShapeWrong,
        Fault::KindsEmpty,
        Fault::KindRepeated,
        Fault::FactRepeated,
        Fault::FactNameMalformed,
        Fault::StateFactMissing,
        Fault::StateFactNotText,
        Fault::FactConflict,
        Fault::AtomNotBuilt,
        Fault::FactNameUnknown,
        Fault::OperationNotPinned,
    ]
    .iter()
    .map(Fault::code)
    .collect();
    if codes.len() != 12 || Fault::Fact(FactRefusal::LimitsReversed).code() != FactRefusal::LimitsReversed.code() {
        return Err(Failure::unequal("the count of codes, and the code of a unit's refusal", &(12, FactRefusal::LimitsReversed.code()), &(&codes, Fault::Fact(FactRefusal::LimitsReversed).code())));
    }
    Ok(())
}
