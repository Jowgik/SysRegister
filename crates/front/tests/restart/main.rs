//! A front restarted on the same databases (ADR 0005 section 9, piece 2; defect 53): the platform wall is reopened, never founded a
//! second time, and a developer's key, used by a new client, still gets its place and still acts and reads. The state a front holds
//! is what its walls' rows hold. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod customer;
mod harness;
mod product;
mod restarted;
