//! A product, a developer and an organization have one id each, issued on the platform wall of the control plane's engine and carried to
//! the product's own engine, which starts them under those ids (docs/design/proposal-control-plane.md, design item 4; contract
//! version 10), over real HTTP. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod across;
mod developer;
mod harness;
mod made;
mod product;
