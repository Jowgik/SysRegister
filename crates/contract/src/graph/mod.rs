//! Graph reads, Jowgik's own GraphQL (ADR 0019): one signed read whose body is a typed query tree over a wall's units, nodes, members,
//! versions and facts. The tree is parsed once (`Tree::parse`), every hop by its own name, so a hop the graph does not hold is refused
//! `GraphHopUndeclared`; it is bounded by the read ceiling (`Tree::bounded`, `DEPTH`, `HOP_ROWS`, `ROWS`), a tree over it refused `GraphOverCeiling`
//! before any row is read; and it is held to the kinds the wall holds in force (`Bounded::declared`), so an undeclared kind, fact or hop
//! is refused with its own code, again before any row is read. Only a `Declared` tree is walked. The shape is the wall's own kind
//! declarations, so no second schema stands beside `GET /v1/contract`. The hops are read by the engine at one head of the wall
//! (`engine::read::graph::Head`); the answer is written from `GraphAnswer`.

pub mod answer;
pub mod bounded;
pub mod declared;
pub mod page;
pub mod parsing;
pub mod tree;

pub use answer::{GraphAnswer, NodeAnswer, NodeHopAnswer, Rooted, UnitAnswer, UnitHopAnswer};
pub use bounded::{Bounded, DEPTH, HOP_ROWS, ROWS};
pub use declared::Declared;
pub use page::{After, Cut, Page};
pub use parsing::RootBody;
pub use tree::{NodeHop, Tree, UnitBranch, UnitHop};
