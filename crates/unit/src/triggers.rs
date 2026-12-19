//! The generic unit kind of the trigger atom (design.md section 4: "the trigger kind (trigger), which describes the trigger unit
//! itself, its origin, signed or caused, and its facts"; founder, 2026-11-19: "yes. one trigger kind. record it"). One class of
//! `shelf::Class`, `Trigger`, declared, numbered and read back by the same `Shelf` and `Body` as every other class. The body holds
//! only what is generic: the attributes of the facts a trigger of the kind states, each sensitive or not, and the trigger's origin,
//! a closed choice (`Origin`). No unit id, no agent id and no developer kind's identity is held here: "kinds are generic
//! description. unit is a realized atom with kinds properties" (founder, 2026-11-16). A kind that names a unit or an agent is the
//! unit's, not the kind's.
//!
//! - `Origin::Signed`: a key signs the trigger (design.md E1).
//! - `Origin::Scheduled`: names a unit kind and a due time, either the kind's own (a first time and a period) or a time fact each
//!   unit of the kind states (an attribute the kind declares). The writer starts, for each unit of the kind whose due time has come
//!   and that the origin has not fired for, one act of the wall's automation agent that calls an Operation kind on that unit, once
//!   per unit per due time, in the order of due time and then unit id (founder, 2026-11-19: "yes. build it and run the bars"). A unit
//!   that states no due time is not due.
//! - `Origin::Reacting`: the writer starts it after an applied act changed a unit of a named kind, and each firing calls an
//!   Operation kind on the units that changed, as the wall's automation agent (founder, 2026-11-19: "the wall's automation agent,
//!   granted at founding"). The call names the attribute the act states and, for each parameter of the Operation kind, the attribute of
//!   the followed kind whose fact on the unit supplies it (founder, 2026-11-19: "yes. build it and run the bars"), so the Operation
//!   kind it names expands to one State step.

mod body;
pub mod call;
mod call_bytes;
mod declaring;
pub mod due;
mod due_bytes;
pub mod kind;
pub mod origin;
mod origin_bytes;

pub use call::Call;
pub use due::{Due, DueCase};
pub use kind::Trigger;
pub use origin::{Origin, OriginCase};
