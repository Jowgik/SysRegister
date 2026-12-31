//! The deploy history (ADR 0005 section 5; defects.md row 147, the console's item (h)): `GET /v1/walls/{wall}/deploys`, every act of
//! the wall whose command carries a kind version, in sealed order: on a project the acts that declare a version, on an environment's
//! wall the moves to one, each applied or refused with its code. A deploy is those acts (`crate::deploy`), so the history is read from
//! the wall's own record and nothing else: each act's transaction (its time and outcome), its stored command (the version it carries,
//! read by the engine's one reader of a carried version, `engine::recorded::Act::carriage`, for a refused act too: design.md 4.7 and
//! 9) and its trigger (the agent and the key that signed it). No store, log or ledger of deploys is kept beside the record.
//!
//! An act that takes a step of a kind's end is listed too, and each act shows the updates it makes, each with its tag and its reason
//! (design.md 4.7; `engine::kind_rules::updates`). A kind that retired has no act of its own: it is shown in `retired`, with the act that
//! recorded its end and that act's reason.
//!
//! The route is a signed wall request proven by the wall's keys, as `GET /v1/walls/{wall}/acts` is, under the same read tag
//! (`Asked::Acts`): it is a reading of the wall's acts, and the proof's hash names the exact target, so a proof for one route is no
//! proof for the other.

mod answers;
pub mod carrying;
pub mod route;

pub use answers::{CarriedAnswer, DeployRowAnswer, DeploysAnswer, RetiredAnswer};
pub use carrying::Carrying;
