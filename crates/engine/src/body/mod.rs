//! The developer's signed JSON body, translated once into the command the writer runs (ADR 0004, ADR 0005 section 5; founder, 2026-11-25:
//! "may the developer's signed JSON become the stored record of each signed act, translated once by the engine?", "yes. do it").
//! This is the one parser from a body's bytes to the engine's own command: it calls the engine's constructors, so a part of a body
//! is held to the same checks as the same part made in Rust, and a body that breaks one is refused with that check's own code. The
//! claim signs the body's hash (`Written::hash`), the body is stored as it was signed (`command::bytes`), and a replay parses the
//! stored bytes again with the ids the first parse issued, so the same body makes the same command (design.md section 9).
//!
//! A body names every part, each list present even when it is empty, and nothing it does not name: an unknown field is refused.
//! An id the body names is the text of a version 7 id; an id the act makes (its transaction, each unit it starts) is not in the body,
//! the engine issues it when the body is parsed (`Ids`), and the outcome and the record show it.

pub mod act_fact;
pub mod action_facts;
pub mod call;
pub mod change;
pub mod class;
pub mod declare;
pub mod erasure;
pub mod expansion;
pub mod fact;
pub mod ids;
pub mod key;
pub mod kind;
pub mod kind_declared;
pub mod kind_end;
pub mod limits;
pub mod link;
pub mod member;
pub mod node_begun;
pub mod operation;
mod parse;
pub mod read;
mod readying;
pub mod refusal;
pub mod stance;
pub mod start;
pub mod transfer;
pub mod value;
pub mod whole;

pub use act_fact::ActFactBody;
pub(crate) use action_facts::updating;
pub use call::{ArgumentBody, CallBody, CalledBody, HandedBody, ItemBody, ListBody};
pub use change::{ChangeBody, TargetBody};
pub use class::ClassBody;
pub use declare::{DeclareBody, FactDeclarationBody};
pub use erasure::ErasureBody;
pub use expansion::Expansion;
pub use fact::FactBody;
pub use ids::{Ids, Source};
pub use key::KeyBody;
pub use kind::{KindBody, UnderBody};
pub use kind_declared::KindDeclaredBody;
pub use kind_end::{EndStepBody, KindEndBody};
pub use limits::{ChoicesBody, LimitsBody};
pub use link::LinkBody;
pub use member::MemberBody;
pub use node_begun::NodeBegunBody;
pub use operation::OperationBody;
pub use read::ReadBody;
pub use stance::StanceBody;
pub use start::{LinkedBody, StartBody};
pub use transfer::TransferBody;
pub use value::ValueBody;
pub use whole::Body;
