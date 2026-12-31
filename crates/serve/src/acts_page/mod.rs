//! A wall's acts read a page at a time, and counted over a window (founder, 2026-12-17: "think what happens when we have 1000 users and
//! orgs. it will become bloated"; contract 20). Both are signed wall reads, proven as every operations route is (`ops::signed_received`
//! over the method, the target and the body), so the query's filters, limit and cursor are under the proof.
//!
//! - `GET /v1/walls/{wall}/acts?agent=&code=&from=&to=&limit=&after=`: the page reads the seal's blocks newest first by their primary
//!   key (`Walls::blocks_page`), then the headers and the triggers of those blocks' transactions only (`Walls::select` with `among`),
//!   each row's tag checked (design.md E4). A filter that leaves a block's act out reads the next blocks, until the page is full or the
//!   wall ends. `next` is the cursor of the page after, made only here (`Cursor`), which names the wall and the sequence the page ended on.
//! - `GET /v1/walls/{wall}/acts/count?from=&to=`: the headers of the window, read through `Read::above` and `Read::below` on the
//!   transaction's time, each tag checked, folded into counts by outcome and by code; no act is listed. A SQL count would count rows
//!   whose tag fails, so none is sent (design.md E4).

pub mod called;
mod count;
pub mod cursor;
pub mod cursor_text;
mod in_window;
mod outcome_shown;
mod page;
mod pairs;
pub mod query;
pub mod window;

pub use cursor::Cursor;
pub use cursor_text::CursorText;
pub(crate) use pairs::pairs;
pub use query::ActsQuery;
pub use window::Window;
