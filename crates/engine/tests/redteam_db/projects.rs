// defects row 44: a wall takes a kind declared by a project that is not its own.

use crate::rig::{Rig, pair, refusal_code, run, shown};
use engine::command::Starting;
use record::value::{Permit, Sides};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};

#[test]
fn isolated_a_wall_cannot_take_a_kind_of_a_project_that_is_not_its_own() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let attrs = rig.attrs.clone();
        let other = rig.another_project().await?;
        let foreign = Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open).map(|body| body.valued(Sides::declare(Permit::Allowed, Permit::Allowed))).and_then(|body| body.measuring(attrs.measure)).map_err(shown)?;
        let kept = Rig::first_of(rig.declares_in(&other, "foreign", vec![foreign]).await?)?;
        let own = rig.under(&other).await?;
        own.does(own.moves_to(&kept)?, "the good case: a wall founded under the second project takes its kind").await?;
        let attack = rig.a.writer.apply(rig.a.moves_across(&other, &kept)?).await;
        let code = refusal_code(&attack, "WON: a wall of the first project took a kind the second project declared")?;
        println!("a wall took a kind of another project: {code}");
        rig.audit(&rig.a).await
    })
}

#[test]
fn isolated_a_kind_of_another_project_under_the_name_of_an_own_kind_cannot_replace_the_own_kind() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let attrs = rig.attrs.clone();
        let other = rig.another_project().await?;
        let stock = Rig::stock_body(&attrs)?;
        let loosened = Entity::new(attrs.state, "draft", Sensitivity::NotSensitive, Access::Open)
            .and_then(|body| body.with(attrs.name, Sensitivity::NotSensitive))
            .and_then(|body| body.with(attrs.count, Sensitivity::NotSensitive))
            .and_then(|body| body.then("draft", "open"))
            .and_then(|body| body.then("open", "closed"))
            .map(|body| body.valued(Sides::declare(Permit::Allowed, Permit::Allowed)))
            .and_then(|body| body.measuring(attrs.measure))
            .map_err(shown)?;
        let (first, second) = pair(rig.declares_in(&other, "stock", vec![stock, loosened]).await?)?;
        let wall = &rig.a;
        let (stock_unit, holder): (Starting, Starting) = (rig.stock("a stock", 1)?, rig.stock("a holder", 2)?);
        wall.does(wall.command("starts two stocks")?.starting(stock_unit.clone()).starting(holder.clone()), "two stocks").await?;
        let overdraw = rig.legs((stock_unit.unit(), &rig.kinds.stock), (holder.unit(), &rig.kinds.stock), 5)?;
        wall.refuses(wall.moving("a stock gives what it does not hold", vec![overdraw.clone()])?, "JG312", "the stock kind of the wall's own project refuses owing").await?;
        let attack = wall.writer.apply(wall.moves_across(&other, &second)?).await;
        let code = refusal_code(&attack, "WON: the wall's own stock kind was replaced by a version of the stock kind of another project that allows owing")?;
        println!("the stock kind replaced by another project's: {code}");
        let _first = first;
        wall.refuses(wall.moving("the same overdraw, after the attempt", vec![overdraw.clone()])?, "JG312", "the stock kind still refuses owing").await?;
        rig.audit(wall).await
    })
}

#[test]
fn enforced_business_data_cannot_be_started_in_the_project_wall_that_only_declares_kinds() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        // The project wall declares the stock kind and never moves to it, so the kind is a definition there, not in force (design.md
        // 4.7: "a wall of definitions with no business data"): a start under it is refused `UnitOfNoKindInForce` (JG1253), and no
        // unit is written.
        let before = rig.units(&rig.project).await?;
        let start = rig.stock("a stock in the project wall", 0)?;
        let command = rig.project.command("starts a stock in the project wall that only declares kinds")?.starting(start);
        let outcome = rig.project.writer.apply(command).await;
        let code = refusal_code(&outcome, "WON: business data started in the project wall that only declares kinds")?;
        let after = rig.units(&rig.project).await?;
        println!("a stock started in the project wall that only declares kinds: {code}; the wall holds {before} then {after} units");
        if code == "JG1253" && before == after { Ok(()) } else { Err(format!("the start was refused {code} and the wall holds {before} then {after} units: want JG1253 and no unit written")) }
    })
}
