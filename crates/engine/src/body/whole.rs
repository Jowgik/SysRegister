//! The body of an act whole.

use crate::body::act_fact::ActFactBody;
use crate::body::call::CalledBody;
use crate::body::change::ChangeBody;
use crate::body::declare::DeclareBody;
use crate::body::erasure::ErasureBody;
use crate::body::key::KeyBody;
use crate::body::kind::UnderBody;
use crate::body::kind_declared::KindDeclaredBody;
use crate::body::kind_end::KindEndBody;
use crate::body::link::LinkBody;
use crate::body::node_begun::NodeBegunBody;
use crate::body::read::ReadBody;
use crate::body::start::StartBody;
use crate::body::transfer::TransferBody;
use serde::Deserialize;

/// The body of an act: every part of it, as the developer signs it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub(super) declarations: Vec<DeclareBody>,
    pub(super) kinds_declared: Vec<KindDeclaredBody>,
    pub(super) nodes_begun: Vec<NodeBegunBody>,
    pub(super) reason: String,
    pub(super) transfers: Vec<TransferBody>,
    pub(super) starts: Vec<StartBody>,
    pub(super) changes: Vec<ChangeBody>,
    pub(super) reads: Vec<ReadBody>,
    pub(super) joins: Vec<LinkBody>,
    pub(super) leaves: Vec<LinkBody>,
    pub(super) keys_begun: Vec<KeyBody>,
    pub(super) keys_ended: Vec<String>,
    pub(super) trigger_facts: Vec<ActFactBody>,
    pub(super) trigger_under: UnderBody,
    pub(super) action_facts: Vec<ActFactBody>,
    pub(super) transaction_facts: Vec<ActFactBody>,
    pub(super) transaction_under: UnderBody,
    pub(super) call: CalledBody,
    /// The erasures the act makes (ADR 0012 step 2). Absent in a body of a contract before 15, which replays as written with no list;
    /// present, even empty, in a body of contract 15 or later.
    pub(super) erasures: Option<Vec<ErasureBody>>,
    /// The step of a kind's end the act takes (design.md 4.7). Absent in a body that takes none, every body written before the step was.
    pub(super) kind_end: Option<KindEndBody>,
}
