//! The writer's judge of kinds (founder, 2026-11-17: "kinds must be enforced by the writer. speed first. kinds also must be
//! passed with design and rust checklists"; "there can't be a may. may is a fallback. in a deterministic system, there's no
//! fallback"). The kinds of a wall are data (`unit`), declared as rows of the engine's own table (`row`), held in memory
//! (`kinds`) and applied to every act by one function (`judge`). An act is described to the judge by the value `act_plan`
//! builds from what the writer holds, and the judge answers `Ok` or the one rule the act breaks, which refuses the act with
//! its cause (`refusal`), recorded as a refused act with its agent and its reason like any other refusal.
//!
//! Nothing here writes a row but the declaration of a kind version (`declare`), and no function here reads the database
//! around the writer's turn: `judge` is pure over the kinds and the plan it is given, so it is as fast as the kinds are few
//! (speed first), and the same kinds and plan give the same answer on every replay.

pub mod act_plan;
pub mod carried;
pub mod declaring;
pub mod ending;
pub mod judge;
pub mod kinds;
pub mod refusal;
pub mod row;
pub mod suggest;
pub mod updates;
