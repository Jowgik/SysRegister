//! The abstract unit's layers against the bars that need no database: correct (each with a good case beside its
//! refusal), deterministic (the leaf), and the refusal codes. Written with the layers; no check is changed to pass.

use base::id;
use support::row::want;
use base::leaf::{self, Domain, Field};
use base::refusal::Refusal;
use base::time::{self, Last, Stamp};

#[test]
fn correct_an_issued_id_parses_back_and_another_version_is_refused() -> Result<(), String> {
    let issued = id::issue();
    let read = id::parse(&issued.to_string()).map_err(|r| format!("an issued id refused: {r:?}"))?;
    if read != issued {
        return Err(format!("{issued} parsed back as {read}"));
    }
    want("a version 4 uuid", id::parse("8b7a2a3e-6f3c-4b8e-9d3a-2f6a1b7c9e01"), Refusal::IdNotVersion7)?;
    want("not a uuid", id::parse("unit-1"), Refusal::IdMalformed)?;
    want("sixteen zero bytes", id::from_bytes([0_u8; 16]), Refusal::IdNotVersion7)?;
    id::from_bytes(*issued.as_bytes()).map(|_same| ()).map_err(|r| format!("an issued id's bytes refused: {r:?}"))
}

#[test]
fn correct_ids_issued_in_one_process_sort_by_issue() -> Result<(), String> {
    let first = id::issue();
    let second = id::issue();
    if first < second { Ok(()) } else { Err(format!("{first} was issued before {second} and does not sort before it")) }
}

#[test]
fn correct_a_stored_time_before_1970_is_refused_and_one_after_is_kept() -> Result<(), String> {
    want("a time below zero", time::parse(-1), Refusal::TimeBeforeEpoch)?;
    let kept = time::parse(0).map_err(|r| format!("1970-01-01 refused: {r:?}"))?;
    if kept == 0 { Ok(()) } else { Err(format!("0 kept as {}", kept)) }
}

#[test]
fn correct_the_writers_time_never_goes_back() -> Result<(), String> {
    let at = |micros: i64| time::parse(micros).map_err(|r| format!("a time refused: {r:?}"));
    let (five, six, four) = (at(5)?, at(6)?, at(4)?);
    let admitted = Last::Never.admit(four).map_err(|r| format!("a wall's first time refused: {r:?}"))?;
    if admitted != Stamp::Taken(four) {
        return Err(format!("a wall's first time {four} was kept as {admitted:?}"));
    }
    for (what, next) in [("the same microsecond", five), ("a later one", six)] {
        let kept = Last::was(five).and_then(|last| last.admit(next)).map_err(|r| format!("{what} refused: {r:?}"))?;
        if kept != Stamp::Taken(next) {
            return Err(format!("{what} was kept as {kept:?}"));
        }
    }
    let back = Last::was(five).and_then(|last| last.admit(four));
    if back != Ok(Stamp::WentBack(five)) {
        return Err(format!("a time before the last: want WentBack at the last time {five}, got {back:?}"));
    }
    let far = time::parse(i64::MAX).map_err(|r| format!("a far time refused: {r:?}"))?;
    let behind = Last::was(far).and_then(|last| last.admit(six));
    if behind == Ok(Stamp::WentBack(far)) { Ok(()) } else { Err(format!("a last time later than any reading: want WentBack at {far}, got {behind:?}")) }
}

#[test]
fn deterministic_a_leaf_is_the_same_for_the_same_fields_and_differs_for_any_other() -> Result<(), String> {
    let id = id::issue();
    let leaf = |domain: Domain, fields: &[Field]| domain.leaf(fields).map_err(|r| format!("{r:?}"));
    let text = |t: &'static str| Field::Text(t.into());
    let one = leaf(Domain::Record, &[Field::Id(id), text("ab"), text("c")])?;
    let again = leaf(Domain::Record, &[Field::Id(id), text("ab"), text("c")])?;
    if one != again {
        return Err(String::from("the same fields gave two leaves"));
    }
    let others = [
        ("the text split elsewhere", leaf(Domain::Record, &[Field::Id(id), text("a"), text("bc")])?),
        ("another domain", leaf(Domain::Transaction, &[Field::Id(id), text("ab"), text("c")])?),
        ("text read as bytes", leaf(Domain::Record, &[Field::Id(id), Field::Bytes(b"ab".as_slice().into()), text("c")])?),
        ("an absent field added", leaf(Domain::Record, &[Field::Id(id), text("ab"), text("c"), Field::Absent])?),
        ("another id", leaf(Domain::Record, &[Field::Id(id::issue()), text("ab"), text("c")])?),
    ];
    for (what, other) in others {
        if other == one {
            return Err(format!("{what} gave the same leaf"));
        }
    }
    Ok(())
}

#[test]
fn correct_a_stored_leaf_is_32_bytes() -> Result<(), String> {
    want("31 bytes", leaf::parse(&[0_u8; 31]), Refusal::LeafNotThirtyTwoBytes)?;
    want("33 bytes", leaf::parse(&[0_u8; 33]), Refusal::LeafNotThirtyTwoBytes)?;
    let leaf = Domain::Block.leaf(&[Field::Int(1)]).map_err(|r| format!("{r:?}"))?;
    let read = leaf::parse(&leaf).map_err(|r| format!("32 bytes refused: {r:?}"))?;
    if read == leaf { Ok(()) } else { Err(String::from("a leaf read back as another")) }
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), String> {
    let all = [
        Refusal::IdMalformed,
        Refusal::IdNotVersion7,
        Refusal::ClockBeforeEpoch,
        Refusal::ClockBeyondRange,
        Refusal::ClockWentBack,
        Refusal::TimeBeforeEpoch,
        Refusal::FieldTooLong,
        Refusal::LeafNotThirtyTwoBytes,
        Refusal::StoredColumnMissing,
        Refusal::StoredNull,
        Refusal::StoredKindMismatch,
        Refusal::StatementMismatch,
        Refusal::StatementNoTable,
        Refusal::StoredIdNotSixteenBytes,
    ];
    let mut codes: Vec<&str> = all.iter().map(|r| r.code()).collect();
    codes.sort_unstable();
    codes.dedup();
    if codes.len() == all.len() { Ok(()) } else { Err(format!("{} refusals share {} codes", all.len(), codes.len())) }
}

/// The one column of the tables made only for the statement checks.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Plain {
    Only,
}

impl sea_query::Iden for Plain {
    fn unquoted(&self) -> &str {
        "only"
    }
}

/// A row whose table has no name.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Nameless;

/// A row of a named table that gives no value for its one column.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Short;

/// A row of a named table that gives its one value.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Whole;

fn named() -> sea_query::TableCreateStatement {
    sea_query::Table::create().table(Plain::Only).col(store::stored::Kind::Int.column(Plain::Only)).to_owned()
}

impl store::stored::Stored for Nameless {
    type Mark = base::mark::Lent;
    type Refusal = Refusal;
    type Column = Plain;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;

    fn table() -> sea_query::TableCreateStatement {
        sea_query::TableCreateStatement::new()
    }

    fn columns() -> Vec<Plain> {
        vec![Plain::Only]
    }

    fn cells(&self) -> Result<Vec<store::stored::Cell>, Refusal> {
        Ok(vec![store::stored::Cell::Int(1)])
    }
}

impl store::stored::Lends for Nameless {}

impl store::stored::Stored for Short {
    type Mark = base::mark::Lent;
    type Refusal = Refusal;
    type Column = Plain;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;

    fn table() -> sea_query::TableCreateStatement {
        named()
    }

    fn columns() -> Vec<Plain> {
        vec![Plain::Only]
    }

    fn cells(&self) -> Result<Vec<store::stored::Cell>, Refusal> {
        Ok(Vec::new())
    }
}

impl store::stored::Lends for Short {}

impl store::stored::Stored for Whole {
    type Mark = base::mark::Lent;
    type Refusal = Refusal;
    type Column = Plain;
    const SEALING: store::stored::Sealing<Self::Column> = store::stored::Sealing::Outside;

    fn table() -> sea_query::TableCreateStatement {
        named()
    }

    fn columns() -> Vec<Plain> {
        vec![Plain::Only]
    }

    fn cells(&self) -> Result<Vec<store::stored::Cell>, Refusal> {
        Ok(vec![store::stored::Cell::Int(1)])
    }
}

impl store::stored::Lends for Whole {}

#[test]
fn correct_a_statement_is_refused_by_the_cause_that_stopped_it() -> Result<(), String> {
    use store::stored::Lends;
    want("a table with no name", Nameless.insert().map(|_built| ()), Refusal::StatementNoTable)?;
    want("columns and values that differ in number", Short.insert().map(|_built| ()), Refusal::StatementMismatch)?;
    Whole.insert().map(|_built| ()).map_err(|r| format!("a whole row refused: {r:?}"))
}
