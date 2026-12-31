//! Money in the definitions file and over the front (ADR 0004; design.md section 5; founder, 2026-11-27: "ai coding agents must be able to
//! build app based on our sdks. same as they use supabase"): an account kind that holds value in measures, a currency being a measure, a
//! transaction kind, the measures a deploy declares in the wall, a transfer written by the measure's name, and the holdings a unit's read
//! shows. Every refusal is asserted by its exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod definitions;
mod harness;
mod money;
