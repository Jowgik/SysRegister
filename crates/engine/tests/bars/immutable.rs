//! Immutable (bar 1): the engine has no path that changes or removes a row it wrote. Its store takes only a `Prepared`, made
//! only from an insert or a select, so a program that passes an update or a delete does not compile: the `compile_fail`
//! examples of `engine::store::Prepared` are those programs, run by `cargo test`, and the register names the type. Here: what
//! the engine binds is the contract's kinds and no other, and a change leaves every row before it as it was.

use crate::common::{Failure, Mounting as _, World, image, ok, one, run};
use engine::bind::{Carrying, Param};
use engine::refusal::Refusal;
use sea_query::{OptionEnum, Value};

#[test]
fn immutable_a_change_is_a_new_row_and_every_row_before_it_stays_as_it_was() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 5, "the start").await?;
        let before = image(&lane.walls, &writer).await?;
        ok(writer.apply(world.change(unit, 3)?).await, "the change")?;
        let after = image(&lane.walls, &writer).await?;
        let pairs = [
            ("units", &before.units, &after.units),
            ("versions", &before.versions, &after.versions),
            ("facts", &before.facts, &after.facts),
            ("holdings", &before.holdings, &after.holdings),
            ("triggers", &before.triggers, &after.triggers),
            ("transactions", &before.headers, &after.headers),
            ("paths", &before.paths, &after.paths),
        ];
        for (table, was, now) in pairs {
            if let Some(lost) = was.iter().find(|row| !now.contains(row)) {
                return Err(Failure::unequal("a row as it was before the change", lost, now).within(table));
            }
        }
        // The headers are the founding act, the first command, the moves the boot makes to the kinds of a unit that holds value, the treasury, the start and two changes.
        let headers = world.moves_to_valued_kinds().await?.len().checked_add(6).ok_or(Failure::overflow("a count of headers"))?;
        if after.versions.len() == 7 && after.holdings.len() == 4 && after.headers.len() == headers {
            Ok(())
        } else {
            Err(Failure::unequal("the versions, holdings and headers after a change added its own rows", &(7_i32, 4_i32, headers), &(after.versions.len(), after.holdings.len(), after.headers.len())))
        }
    })
}

#[test]
fn immutable_the_engine_binds_the_kinds_the_contract_uses_and_refuses_every_other() -> Result<(), Failure> {
    let bound = [
        (Value::Bool(Some(true)), Param::Flag(true)),
        (Value::BigInt(Some(-3)), Param::Int(-3)),
        (Value::String(Some(String::from("a"))), Param::Text(String::from("a"))),
        (Value::Bytes(Some(vec![1, 2])), Param::Bytes(vec![1, 2])),
        (Value::Bool(None), Param::Absent(Carrying::Flag)),
        (Value::BigInt(None), Param::Absent(Carrying::Int)),
        (Value::String(None), Param::Absent(Carrying::Text)),
        (Value::Bytes(None), Param::Absent(Carrying::Bytes)),
        (Value::BigUnsigned(Some(1)), Param::Int(1)),
        (Value::BigUnsigned(None), Param::Absent(Carrying::Int)),
    ];
    for (value, want) in bound {
        match Param::of(value.clone()) {
            Ok(got) if got == want => {}
            other => return Err(Failure::unequal("what a value binds as", &want, &other).within(&value)),
        }
    }
    let not_bound = [
        Value::TinyInt(Some(1)),
        Value::SmallInt(Some(1)),
        Value::Int(Some(1_i32)),
        Value::TinyUnsigned(Some(1)),
        Value::SmallUnsigned(Some(1)),
        Value::Unsigned(Some(1)),
        Value::Float(Some(1.0)),
        Value::Double(Some(1.0_f64)),
        Value::Enum(OptionEnum::None("Kind".into())),
        Value::Char(Some('a')),
    ];
    for value in not_bound {
        match Param::of(value.clone()) {
            Err(Refusal::ValueNotBound) => {}
            other => return Err(Failure::unrefused(&Refusal::ValueNotBound, &other).within(&value)),
        }
    }
    match Param::of(Value::BigUnsigned(Some(u64::MAX))) {
        Err(Refusal::ValueOutOfRange) => {}
        other => return Err(Failure::unrefused(&Refusal::ValueOutOfRange, &other).within("an unsigned number past the database's integer")),
    }
    Ok(())
}
