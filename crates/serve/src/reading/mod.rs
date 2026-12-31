//! The front's read routes that answer from the wall's rows (ADR 0005 section 5; design.md E6: "only through the engine and its read
//! tie"): each is a signed read, proven as every read is (`Front::proven`: the claim names this wall, is within its window, and a
//! current key of the wall signed it), and read through the engine's typed readers (`Walls::select` over a `Read` of one unit's
//! table), never through SQL written here. Each reply is written from the answer type the contract shows (`answer`).

pub mod carriages;
mod carriages_of;
mod engine_rule;
pub mod graph;
mod head;
mod kind_declaring;
mod kind_versions;
mod kinds;
mod node_members;
mod unit_nodes;
mod unit_versions;
mod units_of;
mod usage;

pub use carriages::Carriages;
pub(crate) use carriages_of::carriages_of;
pub(crate) use engine_rule::engine_rule;
