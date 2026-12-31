//! The units of a kind held to a query over real HTTP (founder, 2026-11-27: "to build an app, what a dev needs? create db, connect with be
//! and show via fe"): a filter by fact name, an order by one fact and a page. One program on the developer layer's harness and product
//! (`../dev_layer`, included by path so its fixtures have one home); every refusal is asserted by its exact code. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

#[path = "../dev_layer/harness.rs"]
mod harness;
#[path = "../dev_layer/product.rs"]
mod product;

mod cars;
mod queries;
