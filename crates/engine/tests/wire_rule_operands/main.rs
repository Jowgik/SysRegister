//! G16 (two agents differ), G02 (a holding) and G18 (a series number) through the writer, each held to the fifteen bars of
//! design/core-rules.md by tests named by their bar (`immutable_`, `deterministic_`, `ssot_`, `connected_`, `correct_`, `enforced_`,
//! `atomic_`, `isolated_`, `concurrent_`, `audited_`, `compile_proof_`, `load_`). The writer gives the rule the act's agent, the
//! earlier agent of each fact and the holdings after the act (ADR 0004). No assert macro (clippy.toml): each check returns
//! `Result<(), Failure>`.

mod bars;
mod common;
mod proof;
mod scene;
mod g02;
mod g16;
mod g18;
