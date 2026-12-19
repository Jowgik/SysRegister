//! A node's facts are held to their declarations as a record unit's are (founder-rulings.md#atoms-and-units, 2026-11-12:
//! "phone=abc accepted fails my corrected test.", "limits must be set to pass my enforced test", "not checked fails my
//! enforced test."): a node fact under an attribute no declaration of its wall stands for is refused (JG056), the enforced
//! bar; a node fact of another value type than its declaration's is refused (JG060), the correct bar. Each refusal stands
//! beside the good case it is the other side of. The record unit's two are crates/engine/tests/bars/declared.rs.

use crate::common::{World, ok, one, refused, run, shown};
use engine::declaration::fact::FactDeclaration;
use node::fact::Decision;
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::command::Declare;
use engine::read::Read;
use base::fact::FactType;
use engine::cause::Cause;
use base::id::{self, Uuid};

/// The wall declares `attribute` with `tag` as its value type.
fn declaring(world: &World, attribute: Uuid, tag: FactType) -> Result<engine::command::DeclaringCommand, String> {
    let declaration = FactDeclaration::parse(&attribute.to_string(), &World::limits(tag)).map_err(shown)?;
    Ok(world.declaring("declares an attribute")?.declaring(Declare::Fact(declaration)))
}

#[test]
fn enforced_a_node_fact_under_an_attribute_no_declaration_stands_for_is_refused_with_jg056() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (declared, undeclared) = (id::issue(), id::issue());
        ok(writer.apply(declaring(&world, declared, FactType::YesNo)?).await, "the wall declares a yes or no")?;
        let good = world.starts_as(World::approval(declared, Decision::Approved)?, "an approval under a declared attribute")?;
        ok(writer.apply(good).await, "an approval under a declared attribute")?;
        let before = lane.walls.count::<node::FactRow<base::mark::Read>>(&writer, &Read::<node::FactRow<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let bad = world.starts_as(World::approval(undeclared, Decision::Approved)?, "an approval under no declaration")?;
        let _refusal = refused(writer.apply(bad).await, Cause::Declaration(DeclarationRefusal::AttributeNotDeclared), "a node fact under an attribute no declaration stands for")?;
        let after = lane.walls.count::<node::FactRow<base::mark::Read>>(&writer, &Read::<node::FactRow<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        if after == before { Ok(()) } else { Err(format!("{before} node facts then {after}: the refused fact was written")) }
    })
}

#[test]
fn correct_a_node_fact_of_another_value_type_than_its_declaration_is_refused_with_jg060() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (_lane, writer) = one(&mut world).await?;
        let (flag, text) = (id::issue(), id::issue());
        ok(writer.apply(declaring(&world, flag, FactType::YesNo)?).await, "the wall declares a yes or no")?;
        ok(writer.apply(declaring(&world, text, FactType::Text)?).await, "the wall declares a text")?;
        let good = world.starts_as(World::approval(flag, Decision::Rejected)?, "a yes or no where one is declared")?;
        ok(writer.apply(good).await, "a yes or no where one is declared")?;
        let bad = world.starts_as(World::approval(text, Decision::Approved)?, "a yes or no where text is declared")?;
        let refusal = refused(writer.apply(bad).await, Cause::Declaration(DeclarationRefusal::ValueTypeMismatch), "a node fact of another value type")?;
        if refusal.cause().code() == "JG060" { Ok(()) } else { Err(format!("the code is {}, not JG060", refusal.cause().code())) }
    })
}

#[test]
fn enforced_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_with_jg1205_and_writes_no_unit() -> Result<(), String> {
    // The strict side of the world's agent kind: it describes its state and the world's attribute, and a declared attribute beside
    // them is refused, beside the start of what it describes.
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let stranger = id::issue();
        ok(writer.apply(declaring(&world, stranger, FactType::Text)?).await, "the wall declares a text no kind describes")?;
        ok(writer.apply(world.starts(&world.starting(&world.holder()?)?)?).await, "the good case: a start of what the kind describes")?;
        let count = || async { lane.walls.count::<record::start::Start<base::mark::Read>>(&writer, &Read::<record::start::Start<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown) };
        let before = count().await?;
        let value = base::fact::FactValue::text(base::text::parse("a stranger").map_err(shown)?).map_err(shown)?;
        let other = world.starting(&world.holder()?)?.stating(engine::command::FactAsk::new(stranger, value, record::fact::Stance::Assert));
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        let _refusal = refused(writer.apply(world.starts(&other)?).await, cause, "a start stating an attribute its kind does not describe")?;
        let after = count().await?;
        if after == before { Ok(()) } else { Err(format!("{before} units then {after}: the refused start was written")) }
    })
}
