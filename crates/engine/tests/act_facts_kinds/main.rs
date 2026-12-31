//! Act facts described by their kinds (founder-rulings.md, 2026-11-17: "every unit must have a kind"; 2026-11-16: "unit is a realized atom
//! with kinds properties"; 2026-11-19: "make engine strict." and "ok. make all test stricter"): an Operation kind names the attributes its
//! actions may state and a Transaction kind the attributes its transactions may state, as an Entity kind names those of its unit's facts. The
//! writer refuses a fact its kind does not describe with `AttributeNotInKind`, and the strict door of a carried version refuses a kind that names
//! an attribute the wall does not declare with JG056. Each check is named `<bar>_...` for the bar of docs/design/core-rules.md it holds.
//! Bar 12 (compatibility) is N/A before a first release; bar 13 (mutant) and the privacy bar are out by the founder's word. No assert
//! macro (clippy.toml): each check returns `Result<(), Failure>`.

mod bars;
mod common;
mod programs;
mod replay;
mod scene;
