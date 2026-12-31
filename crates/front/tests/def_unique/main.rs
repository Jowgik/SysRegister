//! A kind's unique facts over real HTTP (design.md 4.3: "the kind marks an attribute unique and the writer refuses two of its units that
//! hold one value (JG1213)"; founder, 2026-11-26: "fact is also kind property"): a kind is made with `Entity::unique` as the engine's own
//! door makes it, declared in a wall by a signed act, and units are started and changed by signed acts. A second unit that holds a held
//! value is refused with the engine's own JG1213 and recorded; two acts racing for one value, one is applied and one is refused. Each
//! fact is unique on its own, by exact value. A key over several facts, case folding and the holder's name wait on his word. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod harness;

use action::operation::Operation;
use base::fact::FactType;
use base::id::{self, Uuid};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use harness::{Client, Reply, Server, body, declared_kind, fact_declared, text, with};
use serde_json::{Value, json};
use support::failure::Failure;
use test_units::wall::widest;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

/// The engine's code of a value another unit of the kind already holds.
const VALUE_HELD: &str = "JG1213";

/// A fact of a note the kind may mark unique.
#[derive(Clone)]
enum Marked {
    Title,
    Code,
}

/// The attributes of one kind of note: its state, its title and its code, each its own so a kind's act declares them whole.
struct Notes {
    name: String,
    state: Uuid,
    title: Uuid,
    code: Uuid,
}

/// A wall founded as its own project, and the server it is on.
struct Scene {
    server: Server,
    client: Client,
}

impl Scene {
    fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let client = Client::found(&server)?;
        Ok(Self { server, client })
    }

    /// A kind of notes named `name`, made by the engine's door with the facts of `unique` marked unique, declared in the project wall
    /// with its facts by a signed act, and moved into the business wall so its units start under it (design.md 4.7: a developer's kinds
    /// are held once, in the project; a wall takes a version by its own sealed move act).
    fn declare(&self, name: &str, unique: &[Marked]) -> Result<Notes, Failure> {
        let notes = Notes { name: String::from(name), state: id::issue(), title: id::issue(), code: id::issue() };
        let mut kind = Entity::new(notes.state, "open", Sensitivity::NotSensitive, Access::Open)?;
        kind = kind.with(notes.title, Sensitivity::NotSensitive)?;
        kind = kind.with(notes.code, Sensitivity::NotSensitive)?;
        kind = kind.then("open", "closed")?;
        for fact in unique {
            kind = match fact {
                Marked::Title => kind.unique(notes.title),
                Marked::Code => kind.unique(notes.code),
            }?;
        }
        let version = Shelf::<Entity>::of(self.client.project()).declared(name, kind)?.1;
        let declaring = with(with(body("declares a kind"), "declarations", json!([fact_declared(notes.state), fact_declared(notes.title), fact_declared(notes.code)]))?, "kinds_declared", json!([declared_kind(&version)]))?;
        let _declared = self.client.act_project(&self.server, &declaring, &Operation::Declare)?.applied("the kind declared in the project")?;
        // The project's chain is sealed and its declaring act of the kind read, so the business wall can move to it.
        self.client.seal_project(&self.server)?;
        let declaring = self.client.declaring_of(&self.server, name)?;
        // The business wall declares the attributes the kind names, then moves to the kind.
        let attributes = with(body("declares the kind's attributes"), "declarations", json!([fact_declared(notes.state), fact_declared(notes.title), fact_declared(notes.code)]))?;
        let _attributes = self.client.act_body(&self.server, &attributes, &Operation::Declare)?.applied("the attributes declared on the business wall")?;
        let standing = [
            FactDeclaration::parse(&notes.state.to_string(), &widest(&FactType::Text))?,
            FactDeclaration::parse(&notes.title.to_string(), &widest(&FactType::Text))?,
            FactDeclaration::parse(&notes.code.to_string(), &widest(&FactType::Text))?,
        ];
        let carried = Carried::moved(self.client.project(), &version, declaring, &standing)?;
        let _moved = self.client.moved(&self.server, "the business wall moves to the kind", &carried)?;
        Ok(notes)
    }

    /// The reply to a start of one note of `notes` with the title `title` and, when it is some, the code `code`.
    fn start(&self, notes: &Notes, title: &str, code: Option<&str>) -> Result<Reply, Failure> {
        let stated = |attribute: Uuid, words: &str| json!({"attribute": attribute.to_string(), "value": text(words), "stance": "assert"});
        let mut facts = vec![stated(notes.state, "open"), stated(notes.title, title)];
        if let Some(words) = code {
            facts.push(stated(notes.code, words));
        }
        let starting = with(body("starts a note"), "starts", json!([{"kind": notes.name, "version": 1_i64, "facts": facts}]))?;
        self.client.act_body(&self.server, &starting, &Operation::Start)
    }
}

/// A second note holding the first note's title is refused with the engine's own JG1213 and recorded; a note of another title is applied,
/// and the units of a kind that marks nothing unique may share a value.
#[test]
fn correct_a_second_unit_holding_a_held_value_is_refused_jg1213() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let (unique, plain) = (scene.declare("Note", &[Marked::Title])?, scene.declare("Plain", &[])?);
    let _first = scene.start(&unique, "first note", None)?.applied("the first note")?;
    scene.start(&unique, "first note", None)?.refused(VALUE_HELD, "a second note holding the first's title")?;
    let _other = scene.start(&unique, "second note", None)?.applied("a note of another title")?;
    let _plain = scene.start(&plain, "first note", None)?.applied("a plain note")?;
    let _again = scene.start(&plain, "first note", None)?.applied("a plain note holding a value another holds")?;
    Ok(())
}

/// Each unique fact is unique on its own: a value of the second fact held by another unit is refused though the first fact differs.
#[test]
fn correct_each_marked_fact_is_unique_alone() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title, Marked::Code])?;
    let _first = scene.start(&notes, "first note", Some("alpha"))?.applied("the first note")?;
    scene.start(&notes, "second note", Some("alpha"))?.refused(VALUE_HELD, "a second note holding the first's code")?;
    scene.start(&notes, "first note", Some("beta"))?.refused(VALUE_HELD, "a second note holding the first's title")?;
    let _free = scene.start(&notes, "third note", Some("beta"))?.applied("a note holding neither value")?;
    Ok(())
}

/// A fact the kind does not mark stays free though another fact of the kind is unique.
#[test]
fn correct_a_fact_that_is_not_marked_may_repeat() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let _first = scene.start(&notes, "first note", Some("alpha"))?.applied("the first note")?;
    let _second = scene.start(&notes, "second note", Some("alpha"))?.applied("a note holding the first's unmarked code")?;
    Ok(())
}

/// A held value is exact: a title that differs in its case is another value (case folding waits on his word).
#[test]
fn correct_a_value_is_compared_exactly() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let _first = scene.start(&notes, "first note", None)?.applied("the first note")?;
    let _cased = scene.start(&notes, "First Note", None)?.applied("a title that differs in its case")?;
    Ok(())
}

/// A refusal is recorded and changes nothing: the refused act leaves no unit, so the value is held by the first unit alone and a later
/// start of a new value is applied.
#[test]
fn correct_a_refused_start_makes_no_unit() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let first = scene.start(&notes, "first note", None)?;
    let _applied = first.applied("the first note")?;
    let refused = scene.start(&notes, "first note", None)?;
    refused.refused(VALUE_HELD, "a second note holding the first's title")?;
    if refused.body.get("units").is_some_and(|units| units.as_array().is_some_and(|listed| !listed.is_empty())) {
        return Err(Failure::unequal("the units a refused start names", &[(); 0], &refused));
    }
    let _next = scene.start(&notes, "next note", None)?.applied("a note of a new value after the refusal")?;
    Ok(())
}

/// A value a unit holds stays held while the unit changes its state: another start of the value is still refused.
#[test]
fn correct_the_holder_keeps_the_value_while_it_changes_state() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let made = scene.start(&notes, "first note", None)?;
    let _applied = made.applied("the first note")?;
    let unit = *made.units()?.first().ok_or_else(|| Failure::missing("unit", &made))?;
    let change = with(body("closes it"), "changes", json!([{"target": {"unit": unit.to_string()}, "facts": [{"attribute": notes.state.to_string(), "value": text("closed"), "stance": "assert"}]}]))?;
    let _closed = scene.client.act_body(&scene.server, &change, &Operation::State)?.applied("the note closed")?;
    scene.start(&notes, "first note", None)?.refused(VALUE_HELD, "a second note after the first changed state")
}

/// A change that gives a unit the value another unit holds is refused too: a start is not the only way in.
#[test]
fn correct_a_change_to_a_held_value_is_refused_jg1213() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let _first = scene.start(&notes, "first note", None)?.applied("the first note")?;
    let second = scene.start(&notes, "second note", None)?;
    let _applied = second.applied("the second note")?;
    let unit = *second.units()?.first().ok_or_else(|| Failure::missing("unit", &second))?;
    let change = with(body("retitles it"), "changes", json!([{"target": {"unit": unit.to_string()}, "facts": [{"attribute": notes.title.to_string(), "value": text("first note"), "stance": "assert"}]}]))?;
    scene.client.act_body(&scene.server, &change, &Operation::State)?.refused(VALUE_HELD, "the second note retitled to the first's title")
}

/// Two acts that start a unit each with one value, sent at once: the wall's one writer takes them in turn, so one is applied and one is
/// refused JG1213, on every round.
#[test]
fn concurrent_two_starts_racing_for_one_value_one_is_applied_and_one_is_refused() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    for round in 0..6_usize {
        let title = format!("raced note {}", "ab".repeat(round.checked_add(1).ok_or_else(|| Failure::overflow("a round"))?));
        let (one, other) = std::thread::scope(|each| {
            let first = each.spawn(|| scene.start(&notes, &title, None));
            let second = each.spawn(|| scene.start(&notes, &title, None));
            (first.join(), second.join())
        });
        let replies = [one.map_err(|panicked| Failure::missing("reply of a racer", &panicked))??, other.map_err(|panicked| Failure::missing("reply of a racer", &panicked))??];
        let applied = replies.iter().filter(|reply| reply.is_applied()).count();
        let refused = replies.iter().filter(|reply| reply.is_refused(VALUE_HELD)).count();
        if applied != 1 || refused != 1 {
            return Err(Failure::unequal("one applied and one refused", &(1, 1, VALUE_HELD), &replies).within(&round));
        }
    }
    Ok(())
}

/// Many acts racing for one value at once: exactly one is applied and every other is refused JG1213.
#[test]
fn concurrent_eight_starts_racing_for_one_value_leave_one_holder() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let replies: Vec<Result<Reply, Failure>> = std::thread::scope(|each| {
        let racers: Vec<_> = (0_u8..8_u8).map(|_racer| each.spawn(|| scene.start(&notes, "one value", None))).collect();
        racers.into_iter().map(|racer| racer.join().map_err(|panicked| Failure::missing("reply of a racer", &panicked)).and_then(|reply| reply)).collect()
    });
    let replies: Vec<Reply> = replies.into_iter().collect::<Result<_, Failure>>()?;
    let applied = replies.iter().filter(|reply| reply.is_applied()).count();
    let refused = replies.iter().filter(|reply| reply.is_refused(VALUE_HELD)).count();
    if applied == 1 && refused == 7 { Ok(()) } else { Err(Failure::unequal("one applied and seven refused", &(1, 7, VALUE_HELD), &replies)) }
}

/// The value a refusal names is never in its answer: the reply to a refused start holds the code and the act's record, and no title.
#[test]
fn private_a_refusal_never_shows_the_value() -> Result<(), Failure> {
    let scene = Scene::made()?;
    let notes = scene.declare("Note", &[Marked::Title])?;
    let _first = scene.start(&notes, "a secret title", None)?.applied("the first note")?;
    let refused = scene.start(&notes, "a secret title", None)?;
    refused.refused(VALUE_HELD, "a second note holding the title")?;
    let shown_text = Value::to_string(&refused.body);
    if shown_text.contains("secret") { Err(Failure::unequal("the value in the refusal", "unshown", &shown_text)) } else { Ok(()) }
}
