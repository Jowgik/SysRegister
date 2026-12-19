//! Value (design.md, section 5; design-gates.md, gate 1): a holding is per unit and per measure, and it changes only by the
//! paths of a transaction. Each path lowers the holding of the unit it leaves and raises the holding of the unit it reaches; a
//! unit's sides are checked on its holding after all the paths of the transaction; value enters only through a unit whose
//! sides let it owe. No start and no change carries a line of value: that is held by the compiler
//! (`tests/compile-proof/programs/atoms/*-line-of-value-*`), so it has no check here. Every check runs against a Postgres
//! that `DATABASE_URL` names, through the engine, and each refusal stands beside its good case.

mod common;
mod holdings;
mod replay;
mod sealed;
