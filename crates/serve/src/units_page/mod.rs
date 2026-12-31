//! A wall's units counted by kind and listed a page at a time (founder, 2026-12-17: "think what happens when we have 1000 users and
//! orgs. it will become bloated"; contract 20). Both are signed wall reads over the method, the target and the body
//! (`ops::signed_received`), so the kind, the limit and the cursor are under the proof.
//!
//! - `GET /v1/walls/{wall}/units/count` and `?kind={name}`: how many units of each kind the read grant reaches, counted by the wall's
//!   writer from its memory (`Writer::unit_counts`, design.md:134 "Decisions read memory"); no row is read and none is listed.
//! - `GET /v1/walls/{wall}/units?kind={name}&limit={n}&after={cursor}`: one page of the kind's units in the order of their ids, read by
//!   the store's keyed page (`Walls::keyed_step`, its plain step), each unit held to the read grant's reach as `units_queried` holds it.
//!   `next` is the cursor of the page after, made only here (`Cursor`), bound to the wall and the kind.

pub mod asked;
mod count;
pub mod cursor;
pub mod cursor_text;
mod page;
mod paged;

pub use asked::UnitsAsked;
pub use cursor::Cursor;
pub use cursor_text::CursorText;
pub use paged::paged;
