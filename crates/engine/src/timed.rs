//! The generic trigger kind in the writer (founder, 2026-11-19: "yes. one trigger kind. record it"; design.md section 4). One kind,
//! `unit::triggers::Trigger`, held as kind data, versioned by the one numbering of `unit::shelf::Shelf`. Its
//! origin is a closed choice: signed (a key signs, E1), scheduled (a first time and a period) or reacting (an applied act changed a
//! unit of a named kind). A caused origin names generically what each firing calls, an Operation kind by name and version; the kind
//! holds no unit id and no agent id.
//!
//! A wall takes a developer's trigger kind as it takes every other kind (founder, 2026-12-15: "Trigger: A"; design.md 4.7): the project
//! declares the version, a definition only that fires nothing there, and each wall's move act carries it here (`Timed::moved_under`),
//! judged on that wall as a declaration is. The move act is the one door: `Declare::Kind`, the older door, is retired (founder,
//! 2026-12-17: "as this is the first public release, I don't see any reason to keep old door"), and an act through it is refused
//! (`Refusal::DeclaringDoorRetired`, JG1451). The versions an act was judged under are those in force at its place in the wall's
//! sequence (`crate::recorded`).
//!
//! The writer holds the kinds in force (`Timed`), and a replay holds them the same way, because the move acts are replayed in
//! their place.
//!
//! A reacting firing is the act of the wall's automation agent (founder, 2026-11-19: "the wall's automation agent, granted at
//! founding"): the agent unit the founding act starts beside the first agent, with the grants the founding states for it. `Timed`
//! holds it once, read from the founding act (`founded`), and a replay reads it from the record the same way. When an applied act
//! changes a unit of the kind a reacting kind follows, the writer starts one act of that agent that calls the operation the kind
//! names and states the number the call holds on each unit that changed. Its grant is checked like any act's (design.md 4.5), the
//! audit names the agent in the act's trigger and the kind, its version and the act that changed the unit in its cause.
//!
//! A scheduled firing (founder, 2026-11-19: "yes. build it and run the bars") is the same act for each unit of the kind the origin
//! names whose due time has come and that the origin has not fired for: the due time is the kind's own (a first time and a period) or a
//! time fact the unit states. One firing is one unit and one due time, in the order of due time and then unit id; its cause is the kind,
//! its version and the due time on the unit (`By::TimeOn`, whose id is the unit's). A unit that states no due time is not due.
//!
//! What a firing states is read from the unit (founder, 2026-11-19: "yes. build it and run the bars"): the kind's call names, for each
//! parameter of its operation, the attribute of the followed kind whose fact supplies it, and at a firing the writer reads each of
//! those facts of the unit as the wall's memory holds them then, the acts before it in the batch included, and calls the operation
//! with them. The kind holds attribute ids and no value, and the engine computes nothing. A unit that lacks a named fact is not
//! fired for by the writer, and a stored firing aimed at such a unit is refused (`FactMissing`): no default stands in for the fact.

mod admission;
pub mod automation;
mod call_holds;
mod counting;
mod due_attribute;
pub mod fired;
pub mod firing;
mod firing_command;
mod firing_read;
mod founded;
pub mod held;
mod judging;
mod moving;
mod name_limits;
pub mod named;
pub mod next;
mod reacting;
pub mod reading;
pub mod refusal;
pub mod replay;
mod schedule;
pub mod scheduled;
pub mod statement;
mod statement_hash;
pub mod target;
mod target_units;
mod trigger_kind;

pub use automation::Automation;
pub(crate) use due_attribute::due_holds;
pub use fired::Fired;
pub use firing::Firing;
pub use held::Timed;
pub use named::Named;
pub use next::Next;
pub use reading::Reading;
pub use scheduled::CATCH_UP;
pub use statement::KindStatement;
pub use target::Target;
