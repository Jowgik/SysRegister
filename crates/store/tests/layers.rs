//! The abstract unit's layers against the bars that need no database: correct (each with a good case beside its
//! refusal), deterministic (the leaf), and the refusal codes. Written with the layers; no check is changed to pass.

use base::id;
use support::failure::Failure;
use support::row::want;
use base::leaf::{self, Domain, Field};
use base::refusal::Refusal;
use base::time::{self, Last, Stamp};

#[test]
fn correct_an_issued_id_parses_back_and_another_version_is_refused() -> Result<(), Failure> {
    let issued = id::issue();
    let read = id::parse(&issued.to_string())?;
    if read != issued {
        return Err(Failure::unequal("the issued id parsed back", &issued, &read));
    }
    want("a version 4 uuid", id::parse("8b7a2a3e-6f3c-4b8e-9d3a-2f6a1b7c9e01"), &Refusal::IdNotVersion7)?;
    want("not a uuid", id::parse("unit-1"), &Refusal::IdMalformed)?;
    want("sixteen zero bytes", id::from_bytes([0_u8; 16]), &Refusal::IdNotVersion7)?;
    Ok(id::from_bytes(*issued.as_bytes()).map(|_same| ())?)
}

#[test]
fn correct_ids_issued_in_one_process_sort_by_issue() -> Result<(), Failure> {
    let first = id::issue();
    let second = id::issue();
    if first < second { Ok(()) } else { Err(Failure::unequal("the order of two ids, the first issued before the second", "ascending", &(first, second))) }
}

#[test]
fn correct_a_stored_time_before_1970_is_refused_and_one_after_is_kept() -> Result<(), Failure> {
    want("a time below zero", time::parse(-1), &Refusal::TimeBeforeEpoch)?;
    let kept = time::parse(0)?;
    if kept == 0 { Ok(()) } else { Err(Failure::unequal("the time kept", &0, &kept)) }
}

#[test]
fn correct_the_writers_time_never_goes_back() -> Result<(), Failure> {
    let (five, six, four) = (time::parse(5)?, time::parse(6)?, time::parse(4)?);
    let admitted = Last::Never.admit(four)?;
    if admitted != Stamp::Taken(four) {
        return Err(Failure::unequal("a wall's first time", &Stamp::Taken(four), &admitted));
    }
    for (what, next) in [("the same microsecond", five), ("a later one", six)] {
        let kept = Last::was(five).and_then(|last| last.admit(next))?;
        if kept != Stamp::Taken(next) {
            return Err(Failure::unequal("the time kept", &Stamp::Taken(next), &kept).within(what));
        }
    }
    let back = Last::was(five).and_then(|last| last.admit(four));
    if back != Ok(Stamp::WentBack(five)) {
        return Err(Failure::unequal("a time before the last", &Stamp::WentBack(five), &back));
    }
    let far = time::parse(i64::MAX)?;
    let behind = Last::was(far).and_then(|last| last.admit(six));
    if behind == Ok(Stamp::WentBack(far)) { Ok(()) } else { Err(Failure::unequal("a last time later than any reading", &Stamp::WentBack(far), &behind)) }
}

#[test]
fn deterministic_a_leaf_is_the_same_for_the_same_fields_and_differs_for_any_other() -> Result<(), Failure> {
    let id = id::issue();
    let leaf = |domain: Domain, fields: &[Field<'_>]| domain.leaf(fields);
    let text = |t: &'static str| Field::Text(t.into());
    let one = leaf(Domain::Record, &[Field::Id(id), text("ab"), text("c")])?;
    let again = leaf(Domain::Record, &[Field::Id(id), text("ab"), text("c")])?;
    if one != again {
        return Err(Failure::unequal("the leaf of the same fields", &one, &again));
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
            return Err(Failure::missing("leaf of its own", &other).within(what));
        }
    }
    Ok(())
}

#[test]
fn correct_a_stored_leaf_is_32_bytes() -> Result<(), Failure> {
    want("31 bytes", leaf::parse(&[0_u8; 31]), &Refusal::LeafNotThirtyTwoBytes)?;
    want("33 bytes", leaf::parse(&[0_u8; 33]), &Refusal::LeafNotThirtyTwoBytes)?;
    let leaf = Domain::Block.leaf(&[Field::Int(1)])?;
    let read = leaf::parse(&leaf)?;
    if read == leaf { Ok(()) } else { Err(Failure::unequal("the leaf read back", &leaf, &read)) }
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), Failure> {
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
    let mut codes: Vec<&str> = all.iter().map(Refusal::code).collect();
    codes.sort_unstable();
    codes.dedup();
    if codes.len() == all.len() { Ok(()) } else { Err(Failure::unequal("the count of the refusals' codes", &all.len(), &codes.len())) }
}

/// The one column of the tables made only for the statement checks.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Plain {
    Only,
}

impl sea_query::Iden for Plain {
    fn unquoted(&self) -> &'static str {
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
fn correct_a_statement_is_refused_by_the_cause_that_stopped_it() -> Result<(), Failure> {
    use store::stored::Lends;
    want("a table with no name", Nameless.insert().map(|_built| ()), &Refusal::StatementNoTable)?;
    want("columns and values that differ in number", Short.insert().map(|_built| ()), &Refusal::StatementMismatch)?;
    Ok(Whole.insert().map(|_built| ())?)
}
