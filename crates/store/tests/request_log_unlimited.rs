//! A request under no limit in the request log (founder, 2026-12-30: "ok. 0"): its line keeps the thirteen columns an earlier engine
//! writes and reads, no cell of them null but those a line could always leave absent, zero where the limit stands, and is read back as
//! `Used::Unlimited`; a limit stated as zero is refused before it is written. No database: the cells are the ones the engine decodes.

use base::id;
use base::mark::Read;
use base::refusal::Refusal;
use store::request_log::{Client, Head, Request, RequestColumn, RequestLine, Used};
use store::stored::{Cell, Cells, Reads, Row, Stored};
use support::failure::Failure;
use support::row::want;

/// A line of a request that made `used` of its key's limit.
fn line(used: Used) -> RequestLine {
    let head = Head::of(String::from("GET"), Some(String::from("GET /v1/walls/{wall}/telemetry")), Client::Named(String::from("sdk/1")));
    RequestLine::of(id::issue(), 1, Request::of(id::issue(), head, 200, 700, id::issue(), id::issue(), used))
}

/// The cells of `line` as the database gives them back.
fn read_back(line: &RequestLine) -> Result<Vec<Cell>, Failure> {
    Ok(line.cells()?.into_iter().map(Cell::read_back).collect())
}

#[test]
fn correct_each_use_of_a_limit_is_read_back_as_it_was_kept() -> Result<(), Failure> {
    for used in [Used::Unlimited { count: 101 }, Used::Within { count: 1, limit: 10 }, Used::Over { limit: 10 }] {
        let kept = line(used);
        let cells = read_back(&kept)?;
        let read = RequestLine::<Read>::read(&Row::of(RequestLine::<Read>::columns(), &cells))?;
        if read.request() != kept.request() {
            return Err(Failure::unequal("the request read back", kept.request(), read.request()));
        }
    }
    Ok(())
}

/// The earlier engine reads the last two cells as a count that may be absent and a limit that may not.
#[test]
fn compatible_a_line_under_no_limit_holds_a_count_and_a_zero_in_the_thirteen_columns() -> Result<(), Failure> {
    let cells = read_back(&line(Used::Unlimited { count: 101 }))?;
    let [.., count, limit] = cells.as_slice() else {
        return Err(Failure::missing("a count and a limit", &cells));
    };
    let last = [count.clone(), limit.clone()];
    let row = Row::of(vec![RequestColumn::Count, RequestColumn::Limit], &last);
    let read = (cells.len(), row.int_or_absent(&RequestColumn::Count)?, row.int(&RequestColumn::Limit)?);
    if read == (13, Some(101), 0) { Ok(()) } else { Err(Failure::unequal("the cells of the line, its count and its limit", &(13, Some(101), 0), &read)) }
}

#[test]
fn enforced_a_stated_limit_of_zero_is_not_written_and_a_request_over_no_limit_is_not_read() -> Result<(), Failure> {
    for used in [Used::Within { count: 1, limit: 0 }, Used::Over { limit: 0 }] {
        want("a line whose stated limit is zero", line(used).cells(), &Refusal::StoredKindMismatch)?;
    }
    want("a line over no limit", Used::stored(None, 0), &Refusal::StoredKindMismatch)
}
