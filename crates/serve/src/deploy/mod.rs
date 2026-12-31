//! The deploy (ADR 0005 section 5; founder, 2026-11-27: "put an agent and build it. portal will need it."): `POST /v1/walls/{wall}/deploy`,
//! one route that takes a project, the text of its definitions file and the environment to move, and brings the environment's wall to
//! the version the file writes. The project declares the facts and the kind versions the file names that it does not hold; the wall
//! declares the facts its kinds name that it does not hold and moves to each kind's version by its own sealed move act, the project's
//! sealed declaring act carried in it (design.md 4.7). A move refused because units break it is refused with the engine's own code and
//! every unit and node that breaks it (`MoveBreaksUnit`, `engine::outcome::Named`).
//!
//! A kind the wall holds that the file no longer holds is not dropped: the deploy that leaves it out deprecates it by an act of the wall, and
//! a deploy that holds it again before its end puts it back by another (design.md 4.7; `ends`). The kind retires at the end recorded, which
//! the developer moves by an act of its own (`engine::kind_rules::ending::EndStep::EndsAt`), signed as any act is.
//!
//! The front holds no developer's secret (design.md E1), so it signs no act. The deploy is a reconciliation the developer's `jowgik`
//! command drives: each call carries the file's text and the acts signed so far, which the front applies in order; its answer says what
//! stands (`applied`, `refused`), which kinds wait for the sealer to sign their declaring act (`sealing`), and what is left to sign
//! (`next`), each step with the exact facts or attributes of its act. The plan is a pure function of the file and of the project's and
//! the wall's own records, so a deploy that stops anywhere is finished by running it again.

pub mod act;
mod answer;
pub mod asked;
mod asked_hash;
mod body;
pub mod ends;
pub mod moving;
mod moving_step;
mod parsing;
pub mod planned;
mod planning;
mod request;
mod route;
mod signing;
mod standing;
mod step;
mod step_command;
mod step_making;
pub mod target;
pub mod target_version;

pub use act::Act;
pub use answer::{AppliedAnswer, DeployAnswer, KindEndsAnswer, RefusedAnswer, UnrecordedAnswer};
pub use asked::Deploy;
pub use body::{DeployAct, DeployBody};
pub use ends::{Ends, Signs};
pub use moving::Moving;
pub use planned::Planned;
pub use step::StepAnswer;
pub use target::Target;
pub(crate) use standing::standing_of;
