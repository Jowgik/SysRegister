//! The front's read routes the developer console waits on (ADR 0005 section 5, ADR 0004; founder, 2026-11-25: "I WANT THEM FINISHED"): one
//! program, one module per route, on one setup (`setup`). Each route is asked over real HTTP of a wall whose kinds, units and node the
//! scene made through the developer's signed body, under the same claim and key checks as the front's other reads, and each refusal is
//! asserted by its exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod api_readback;
mod asked;
mod declaring;
mod grants;
mod heads;
mod kind_versions;
mod kinds;
mod kinds_parts;
mod kinds_sensitive;
mod members;
mod narrow;
mod outcome_whole;
mod read_grant;
mod scene;
mod sealed;
mod setup;
mod unit_nodes;
mod units;
mod versions;
mod agents;
