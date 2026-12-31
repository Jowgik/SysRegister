//! The developer's keys over real HTTP (ADR 0005 section 4; founder, 2026-11-27: "we take supbase key model", "yes. agreed", "ok."): the
//! front founds each wall with a one-time key it ends, begins the developer's Sandbox and Production keys, and shows each secret once.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod ended;
mod factor;
mod harness;
mod join_teammate;
mod none_founded;
mod product;
mod shown_once;
mod signed;
