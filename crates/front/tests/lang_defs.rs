//! The definitions the SDKs write from the developer's language (ADR 0005 section 5; sdk/typescript/src/define.ts, sdk/python/src/jowgik/define.py):
//! the one hand-written text both SDKs are held equal to, byte for byte (sdk/typescript/test/fixtures/lang-defs.json), is read by the front's own
//! parser and compiled as the deploy route compiles it, and every kind and fact comes out as the fixture states it. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

use base::id;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::kinds::{Held, HeldKind};
use contract::definitions::{Compiled, Definitions, Declared};
use contract::names::Names;
use support::failure::Failure;
use unit::shelf::Class;

const FIXTURE: &str = include_str!("../../../sdk/typescript/test/fixtures/lang-defs.json");

fn compiled() -> Result<(Names, Compiled), Failure> {
    let names = Names::of(id::issue());
    let made = Definitions::parse(FIXTURE).map_err(|refused| Failure::from(refused).within("parse"))?.compile(&names, FIXTURE).map_err(|refused| Failure::from(refused).within("compile"))?;
    Ok((names, made))
}

fn kind<'c>(made: &'c Compiled, name: &'static str) -> Result<&'c Declared, Failure> {
    made.kinds().iter().find(|each| each.name() == name).ok_or_else(|| Failure::missing(name, &made.kinds().iter().map(Declared::name).collect::<Vec<_>>()))
}

#[track_caller]
fn same<T: PartialEq + std::fmt::Debug>(got: &T, want: &T, what: &'static str) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

/// The fixture parses and compiles: three kinds in the file's order, each with its class and its facts in the file's order.
#[test]
fn correct_the_three_kinds_are_read_in_the_files_order_with_their_classes_and_facts() -> Result<(), Failure> {
    let (_names, made) = compiled()?;
    let named: Vec<&str> = made.kinds().iter().map(Declared::name).collect();
    same(&named, &vec!["Note", "Customer", "Robot"], "the kinds")?;
    let note = kind(&made, "Note")?;
    same(&note.class(), &Class::Entity, "Note's class")?;
    same(&note.facts().to_vec(), &["status", "title", "price", "published_at"].map(String::from).to_vec(), "Note's facts")?;
    let customer = kind(&made, "Customer")?;
    same(&customer.class(), &Class::Entity, "Customer's class")?;
    same(&customer.facts().to_vec(), &["stage", "email", "subscribed", "score", "balance", "avatar"].map(String::from).to_vec(), "Customer's facts")?;
    let robot = kind(&made, "Robot")?;
    same(&robot.class(), &Class::Agent, "Robot's class")?;
    same(&robot.facts().to_vec(), &["mode", "title", "armed"].map(String::from).to_vec(), "Robot's facts")
}

/// Twelve facts are named and `title`, named by two kinds with one limit, is declared once; every attribute is the project's naming of its name.
#[test]
fn correct_a_fact_two_kinds_share_is_declared_once_and_every_attribute_is_the_projects_naming() -> Result<(), Failure> {
    let (names, made) = compiled()?;
    same(&made.declarations().len(), &12, "the declarations")?;
    let wanted = ["status", "title", "price", "published_at", "stage", "email", "subscribed", "score", "balance", "avatar", "mode", "armed"];
    let held: Vec<_> = made.declarations().iter().map(FactDeclaration::attribute).collect();
    let mut expected = Vec::new();
    for name in wanted {
        expected.push(names.attribute(name).map_err(|refused| Failure::from(refused).within(name))?);
    }
    same(&held, &expected, "the declared attributes, in the order the file first names them")
}

/// Each kind's stored body is read back by its class's own codec: the bodies the compile made are bodies the engine holds.
#[test]
fn correct_each_compiled_body_is_read_back_by_its_classs_own_codec() -> Result<(), Failure> {
    let (_names, made) = compiled()?;
    for each in made.kinds() {
        let _held = Held::stored(each.class().number(), each.name(), 1, each.body()).map_err(|rule| Failure::from(rule).within(each.name()))?;
    }
    Ok(())
}
