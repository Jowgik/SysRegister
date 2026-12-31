//! The usage route's `monthlyActiveUsers` meter, read from the record itself (defect 112; ADR 0008; design.md 4: Agent is "the kind of
//! every actor that signs an act"): the monthly active users of a product are the distinct agents that signed at least one applied act
//! on the product's live walls in the period. The product is the one the platform wall states the asked wall of, so any wall of a product,
//! its sandbox walls among them, answers the same count; a wall of the sandbox environment is never counted (design.md 8: the sandbox is
//! only for testing). Each live wall is read through the engine's typed path (`Walls::select`): its signed triggers in the period, by the
//! store's own columns (a proof key held, so no act a kind caused), then the applied transactions among theirs (no refusal held). No
//! second ledger is kept: the stored acts are the one source.

pub mod counted;
mod monthly;

pub use counted::Active;
