//! The trigger atom in the definitions file: each origin made into the trigger unit's own body and read back as written, the call
//! pinned to the version deploy holds, and each refusal on its own code with the line and field it names.

use base::id;
use contract::definitions::Fault;
use contract::names::Names;
use contract::trigger_def::{Failed, Standing, Trouble, TriggerFile};
use std::collections::{BTreeMap, BTreeSet};
use support::failure::Failure;
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Body;
use unit::triggers::{Due, Origin, Trigger};

/// A project's names, every fact name of the tests declared, and the operation `settle` held at version 3.
struct Scene {
    names: Names,
    declared: BTreeSet<id::Uuid>,
    pinned: BTreeMap<String, i64>,
}

impl Scene {
    fn new() -> Result<Self, Failure> {
        let names = Names::of(id::issue());
        let mut declared = BTreeSet::new();
        for name in ["due_at", "amount", "balance", "note"] {
            let _fresh = declared.insert(names.attribute(name)?);
        }
        Ok(Self { names, declared, pinned: BTreeMap::from([(String::from("settle"), 3)]) })
    }

    /// The text read as a trigger kind and made: the outer error is a text that is not the shape, the inner the kind's own refusal.
    fn made(&self, text: &str) -> Result<Result<Trigger, Failed>, Failure> {
        let file: TriggerFile = serde_json::from_str(text)?;
        Ok(file.make(&Standing::new(&self.names, &self.declared, &self.pinned, text)).map(|made| made.body().clone()))
    }

    /// The body the text makes.
    fn make(&self, text: &str) -> Result<Trigger, Failure> {
        self.made(text)?.map_err(|failed| Failure::missing("trigger body of the text", &failed))
    }
}

const SIGNED: &str = r#"{"name":"Sale","origin":{"type":"signed"},"facts":[{"name":"amount","sensitive":false},{"name":"note","sensitive":true}]}"#;

const SCHEDULED: &str = r#"{
  "name": "Late",
  "origin": {
    "type": "scheduled",
    "follows": "Invoice",
    "due": {"type": "fact", "name": "due_at"},
    "calls": {"operation": "settle", "target": "balance", "stated": "amount", "sources": [{"parameter": "amount", "fact": "amount"}]}
  },
  "facts": []
}"#;

const REACTING: &str = r#"{
  "name": "Settle",
  "origin": {
    "type": "reacting",
    "follows": "Invoice",
    "calls": {"operation": "settle", "target": "balance", "stated": "amount", "sources": [{"parameter": "amount", "fact": "amount"}]}
  },
  "facts": [{"name": "note", "sensitive": false}]
}"#;

#[test]
fn correct_a_signed_kind_holds_its_facts_marked_and_its_bytes_read_back_as_the_unit_reads_them() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let body = scene.make(SIGNED)?;
    if body.origin() != &Origin::Signed {
        return Err(Failure::unequal("the origin", &Origin::Signed, body.origin()));
    }
    let mut bytes = Vec::new();
    body.put(&mut bytes);
    let read = <Trigger as Body>::get(&mut bytes.as_slice())?;
    if read != body {
        return Err(Failure::unequal("the body read back", &body, &read));
    }
    Ok(())
}

#[test]
fn correct_a_scheduled_kind_due_at_a_unit_fact_pins_its_call_to_the_version_deploy_holds() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let body = scene.make(SCHEDULED)?;
    match body.origin() {
        Origin::Scheduled { follows, due: Due::Fact { attribute }, calls } => {
            if follows != "Invoice" || *attribute != scene.names.attribute("due_at")? || calls.version() != 3 || calls.operation() != "settle" {
                return Err(Failure::unequal("the origin", "due_at, calling settle at version 3", body.origin()));
            }
            Ok(())
        }
        Origin::Signed | Origin::Reacting { .. } | Origin::Scheduled { .. } => Err(Failure::missing("schedule at a fact", body.origin())),
    }
}

#[test]
fn correct_a_scheduled_kind_with_its_own_period_and_a_reacting_kind_are_made_by_their_own_doors() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let periodic = SCHEDULED.replace(r#"{"type": "fact", "name": "due_at"}"#, r#"{"type": "period", "first": 4102444800000000, "period": 1000000}"#);
    match scene.make(&periodic)?.origin() {
        Origin::Scheduled { due: Due::Period { first: 4_102_444_800_000_000, period: 1_000_000 }, .. } => {}
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => return Err(Failure::missing("schedule of its own period", other)),
    }
    match scene.make(REACTING)?.origin() {
        Origin::Reacting { follows, calls } if follows == "Invoice" && calls.version() == 3 => Ok(()),
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(Failure::missing("reacting origin", other)),
    }
}

#[test]
fn correct_the_same_file_gives_the_same_bytes_every_time() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let mut first = Vec::new();
    let mut second = Vec::new();
    scene.make(REACTING)?.put(&mut first);
    scene.make(REACTING)?.put(&mut second);
    if first == second { Ok(()) } else { Err(Failure::unequal("the bytes of two compiles of one file", &first, &second)) }
}

#[test]
fn enforced_a_call_to_an_operation_deploy_holds_no_version_of_is_refused_on_its_line() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let text = SCHEDULED.replace("\"settle\"", "\"refund\"");
    match scene.made(&text)? {
        Err(failed) if failed.trouble() == Trouble::OperationNotPinned && failed.code() == "JG1593" && failed.line() == 7 && failed.field() == "kinds.Late.operation" => Ok(()),
        other => Err(Failure::unequal("the refusal's code and line", &("JG1593", 7), &other)),
    }
}

#[test]
fn enforced_a_fact_name_the_project_does_not_declare_is_refused_by_its_own_code() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let text = SIGNED.replace("\"note\"", "\"nowhere\"");
    match scene.made(&text)? {
        Err(failed) if failed.trouble() == Trouble::Definitions(Fault::FactNameUnknown) && failed.code() == "JG1550" => Ok(()),
        other => Err(Failure::unequal("the refusal's code", "JG1550", &other)),
    }
}

#[test]
fn enforced_the_unit_refuses_a_period_below_one_a_fact_listed_twice_and_a_blank_source_set() -> Result<(), Failure> {
    let scene = Scene::new()?;
    let slow = SCHEDULED.replace(r#"{"type": "fact", "name": "due_at"}"#, r#"{"type": "period", "first": 4102444800000000, "period": 0}"#);
    let twice = SIGNED.replace("\"note\"", "\"amount\"");
    let bare = REACTING.replace(r#"[{"parameter": "amount", "fact": "amount"}]"#, "[]");
    for (text, want) in [(slow, KindRefusal::Unsatisfiable), (twice, KindRefusal::AttributeRepeated), (bare, KindRefusal::Unsatisfiable)] {
        match scene.made(&text)? {
            Err(failed) if failed.trouble() == Trouble::Kind(want.clone()) => {}
            other => return Err(Failure::unrefused(&want, &other)),
        }
    }
    Ok(())
}

// The same cases again, each through the file's own compile, `Definitions::compile_with`, not the atom's module alone: a full
// definitions file with the Invoice kind that declares the facts and a trigger kind holding the test's trigger text.

/// The Invoice kind that declares the facts the trigger kinds below name, written once for every file.
const FILE_INVOICE: &str = r#"{"name":"Invoice","atom":"entity","access":"open","state":"status","first":"draft","steps":[],"facts":[{"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":8,"format":["letter"],"choices":"any"}},{"name":"due_at","sensitive":false,"required":false,"limits":{"type":"time","earliest":0,"latest":4102444800000000}},{"name":"amount","sensitive":false,"required":false,"limits":{"type":"amount","least":0,"most":1000000}},{"name":"balance","sensitive":false,"required":false,"limits":{"type":"amount","least":0,"most":1000000}},{"name":"note","sensitive":false,"required":false,"limits":{"type":"text","shortest":0,"longest":80,"format":["letter"],"choices":"any"}}]}"#;

/// A project's names and the operation `settle` held at version 3, as a deploy hands them to the file's compile.
struct FileScene {
    names: Names,
    pinned: BTreeMap<String, i64>,
}

impl FileScene {
    fn new() -> Self {
        let names = Names::of(id::issue());
        Self { names, pinned: BTreeMap::from([(String::from("settle"), 3)]) }
    }

    /// The file of the trigger `text`: its Invoice kind and a trigger kind holding `text` as its trigger part.
    fn file(text: &str) -> String {
        let head = r#"{"kinds":["#;
        let trigger = r#",{"name":"Event","atom":"trigger","access":"closed","state":"","first":"","steps":[],"facts":[],"trigger":"#;
        [head, FILE_INVOICE, trigger, text, "}]}"].concat()
    }

    /// The compile of the file of `text`.
    fn compiled(&self, text: &str) -> Result<contract::definitions::Compiled, contract::definitions::Refused> {
        let whole = Self::file(text);
        contract::definitions::Definitions::parse(&whole)?.compile_with(&self.names, &whole, &self.pinned)
    }

    /// The trigger body the file makes, read back by the trigger class's own codec.
    fn make(&self, text: &str) -> Result<Trigger, Failure> {
        let compiled = self.compiled(text)?;
        let kind = compiled.kinds().iter().find(|kind| kind.class() == unit::shelf::Class::Trigger).ok_or_else(|| Failure::missing("trigger kind", text))?;
        let mut bytes = kind.body();
        Ok(<Trigger as Body>::get(&mut bytes)?)
    }

    /// The refusal of the compile of the file of `text`, which must not compile.
    fn refused(&self, text: &str) -> Result<contract::definitions::Refused, Failure> {
        match self.compiled(text) {
            Ok(_compiled) => Err(Failure::missing("refusal of the file", text)),
            Err(refused) => Ok(refused),
        }
    }
}

/// The line of `text` that holds `needle`, counted from 1.
fn file_line_of(text: &str, needle: &str) -> Result<usize, Failure> {
    text.lines().position(|line| line.contains(needle)).and_then(|at| at.checked_add(1)).ok_or_else(|| Failure::missing("line of the needle", text).within(needle))
}

#[test]
fn correct_the_file_compiles_a_signed_trigger_through_its_own_door() -> Result<(), Failure> {
    let scene = FileScene::new();
    let body = scene.make(SIGNED)?;
    if body.origin() != &Origin::Signed {
        return Err(Failure::unequal("the origin", &Origin::Signed, body.origin()));
    }
    let mut bytes = Vec::new();
    body.put(&mut bytes);
    let read = <Trigger as Body>::get(&mut bytes.as_slice())?;
    if read != body {
        return Err(Failure::unequal("the body read back", &body, &read));
    }
    Ok(())
}

#[test]
fn correct_the_file_pins_a_scheduled_calls_version() -> Result<(), Failure> {
    let scene = FileScene::new();
    let body = scene.make(SCHEDULED)?;
    match body.origin() {
        Origin::Scheduled { due: Due::Fact { attribute }, calls, .. } => {
            if *attribute != scene.names.attribute("due_at")? || calls.version() != 3 || calls.operation() != "settle" {
                return Err(Failure::unequal("the origin", "due_at, calling settle at version 3", body.origin()));
            }
            Ok(())
        }
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(Failure::missing("schedule at a fact", other)),
    }
}

#[test]
fn correct_the_file_makes_the_periodic_and_reacting_origins() -> Result<(), Failure> {
    let scene = FileScene::new();
    let periodic = SCHEDULED.replace(r#"{"type": "fact", "name": "due_at"}"#, r#"{"type": "period", "first": 4102444800000000, "period": 1000000}"#);
    match scene.make(&periodic)?.origin() {
        Origin::Scheduled { due: Due::Period { first: 4_102_444_800_000_000, period: 1_000_000 }, .. } => {}
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => return Err(Failure::missing("schedule of its own period", other)),
    }
    match scene.make(REACTING)?.origin() {
        Origin::Reacting { follows, calls } if follows == "Invoice" && calls.version() == 3 => Ok(()),
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(Failure::missing("reacting origin", other)),
    }
}

#[test]
fn enforced_the_file_refuses_an_unpinned_call_on_its_line() -> Result<(), Failure> {
    let scene = FileScene::new();
    let text = SCHEDULED.replace("\"settle\"", "\"refund\"");
    let refused = scene.refused(&text)?;
    let whole = FileScene::file(&text);
    let line = file_line_of(&whole, "\"operation\"")?;
    if refused.fault() == Fault::OperationNotPinned && refused.code() == "JG1590" && refused.line() == line && refused.field() == "kinds.Late.operation" {
        Ok(())
    } else {
        Err(Failure::unequal("the refusal's code and line", &("JG1590", line), &refused))
    }
}

#[test]
fn enforced_the_file_refuses_an_undeclared_fact() -> Result<(), Failure> {
    let scene = FileScene::new();
    let text = SIGNED.replace("\"note\"", "\"nowhere\"");
    let refused = scene.refused(&text)?;
    if refused.fault() == Fault::FactNameUnknown && refused.code() == "JG1550" {
        Ok(())
    } else {
        Err(Failure::unequal("the refusal's code", "JG1550", &refused))
    }
}

#[test]
fn enforced_the_file_refuses_an_unsatisfiable_period_a_repeated_fact_and_a_blank_source() -> Result<(), Failure> {
    let scene = FileScene::new();
    let slow = SCHEDULED.replace(r#"{"type": "fact", "name": "due_at"}"#, r#"{"type": "period", "first": 4102444800000000, "period": 0}"#);
    let twice = SIGNED.replace("\"note\"", "\"amount\"");
    let bare = REACTING.replace(r#"[{"parameter": "amount", "fact": "amount"}]"#, "[]");
    for (text, want) in [(slow, KindRefusal::Unsatisfiable), (twice, KindRefusal::AttributeRepeated), (bare, KindRefusal::Unsatisfiable)] {
        let refused = scene.refused(&text)?;
        if refused.fault() != Fault::Kind(want.clone()) {
            return Err(Failure::unequal("the refusal", &want, &refused));
        }
    }
    Ok(())
}
