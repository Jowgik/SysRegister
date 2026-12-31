//! The agent kind (founder, 2026-11-18, "yes" to "is Agent a generic unit kind in the crates, with developer agent kinds
//! (employee, customer account) built on it?"; "1. every actor" to "every actor that signs an act (a person, a company's
//! service, an AI agent)"; "for jowgik api, it doesn't matter if a person or company or ai is working. all goes through under
//! the same 15 bars and grants"). One kind for every actor: no variant here says person, company or AI, and the engine tells
//! agents apart nowhere (founder-rulings.md#identity-agent-permission, 2026-11-09). What an agent unit holds in the engine, the
//! origin keys it signs with and the grant nodes it is a member of, is the engine's and the node's; the kind declares the
//! agent's facts, each marked sensitive or not, its state attribute, its first state, its steps and the rules over its facts as
//! `Entity` does, through the same owner (`records::Facets`, reached by `records::Stateful`), so a developer's employee or
//! customer account is this kind with the facts that developer declares. An agent is started by one act. It declares no
//! measure, so an agent holds no value, and it is no membership.

mod body;
pub mod kind;

pub use kind::Agent;
