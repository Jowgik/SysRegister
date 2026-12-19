//! The red team's database attacks (docs/plan.md, step 4; founder, 2026-11-24: "we act as users and try to break. red team. max
//! effort. if red team wins, our design is bad"). Each test is a hostile developer with a valid key against a real Postgres, through
//! the doors the engine has: `Writer::apply`, the typed readers of `Walls`, and the record's own determinism check. Each names the
//! promise it tries to break (docs/promises.md, the fifteen bars), asserts the refusal with its code, and stands beside its good
//! case, so a refusal cannot pass for the wrong reason. A test that shows the engine accepting what a promise forbids is a finding:
//! it stays failing and its message says what got through ("WON"). One test binary, its own `rig`, so no existing test file or
//! helper changes.

mod doors;
mod immutable;
mod moves;
mod moves43;
mod nodes;
mod projects;
mod race;
mod readers;
mod rig;
mod rules;
mod trail;
