//! The generic trigger kind (founder, 2026-11-19: "yes. one trigger kind. record it"; design.md section 4): one class, `Trigger`,
//! whose body holds only generic properties, the attributes of the facts a trigger states and its origin, signed or caused. `kinds`
//! holds the checks of the body and of its declaration through the real `Writer`. Every check that reaches the writer runs against
//! a Postgres 17.11 that `DATABASE_URL` names.
//!
//! These checks replace `tests/timed` and `tests/job_pending`, the checks of the removed three-class kinds and of the removed job,
//! deleted by the founder's ruling of 2026-11-19 ("yes. keep every check", docs/founder-rulings.md#the-test).

mod kinds;
mod shared;
mod firing;
mod scheduled;
mod shop;
mod args;
