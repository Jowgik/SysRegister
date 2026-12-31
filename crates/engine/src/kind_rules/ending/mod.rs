//! The end of a kind on a wall (design.md 4.7: "A kind a developer's definitions file no longer holds is not dropped: it enters
//! deprecation, recorded on the wall by the deploy that left it out, with a window of three months that the developer may lengthen or
//! shorten by a recorded act; at the window's end the kind is retired"). Each step is one act of the wall whose action states which step
//! it is and the kind's name, and, for a moved end, the end: fixed attributes the engine holds for every wall, as it holds those of a
//! carried version (`kind_rules::carried`), so the step is sealed with its act, with who signed it and why.
//!
//! The end of a deprecation is counted from the act's own recorded time, and whether a kind is retired is judged at the recorded time of
//! the act asked about, so no decision reads a clock and a replay gives every act the outcome it had.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod attributes;
pub mod kind_end;
pub mod refusal;
pub mod step;

pub use kind_end::KindEnd;
pub use refusal::EndRefusal;
pub use step::{EndStep, EndStepCase};
