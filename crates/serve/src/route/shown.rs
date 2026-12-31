//! A route as the contract shows it.

use super::door::under_product;
use super::{AFTER, AGENT_FILTER, AT_FILTER, CODE_FILTER, DATE_FILTER, FROM_FILTER, LIMIT, MEASURE_FILTER, ORIGIN_HEADER, PRODUCT_HEADER, Route, TO_FILTER};
use crate::act_answer::{ActAnswer, FoundingAnswer};
use crate::byname::{NamedActAnswer, NamedUnitAnswer};
use crate::deploy::DeployAnswer;
use crate::deploys::DeploysAnswer;
use crate::effects::EffectAnswerBody;
use crate::grants::GrantsAnswer;
use crate::keeper::{DeleteAnswer, KeyAnswer, KeysAnswer, NewKeyAnswer};
use crate::keys::PlaceAnswer;
use crate::kinds::{KindVersionsAnswer, KindsAnswer};
use crate::operations::OperationsAnswer;
use crate::ops::{ExportAnswer, ReadinessRunAnswer, ReadinessRunsAnswer, VerifyAnswer, WebhookAnswer, WebhooksAnswer};
use crate::outcome::OutcomeAnswer;
use crate::telemetry::TelemetryAnswer;
use crate::agents::AgentKeysAnswer;
use crate::platform::{InvitedAnswer, RemovedAnswer, RenameAnswer, RestoreAnswer, StopAnswer};
use crate::published::page_limit;
use base::limits::{OPERATIONS_PAGE_ENVIRONMENTS, PAGE_ENTRIES};
use contract::acts::{ActsAnswer, ActsCountAnswer};
use contract::anchored::{DeclaringAnswer, HeadAnswer};
use contract::answer::{MembersAnswer, UnitNodesAnswer, UnitsAnswer, UsageAnswer, VersionsAnswer};
use contract::customer::{AsOfAnswer, DatedAnswer, StatementAnswer};
use contract::export::{ExportDumpAnswer, FORMAT};
use contract::token::{SignedInAnswer, TokenKeyAnswer, TokenKeysAnswer};
use contract::units::{UnitCountsAnswer, UnitsPageAnswer};
use contract::wire::{KIND, ORGANIZATION, PROOF_HEADER};
use serde_json::{Value, json};

impl Route<'_> {
    /// What the route carries besides its path and its body: its query, its header and its answer, as the contract shows them.
    fn carried(&self) -> Value {
        let (proof, portal) = (json!({PROOF_HEADER: "proof"}), json!({PROOF_HEADER: "portal proof over the request"}));
        match self {
            Self::Contract | Self::Platform | Self::Reads { .. } => json!({}),
            Self::Acts { .. } => json!({"answer": ActAnswer::schema()}),
            Self::Founding { .. } => json!({"header": portal, "answer": FoundingAnswer::schema()}),
            Self::Walls | Self::Developer | Self::Products | Self::Members { .. } | Self::Live { .. } => json!({"header": portal}),
            Self::Outcome { .. } => json!({"header": proof, "answer": OutcomeAnswer::schema()}),
            Self::Replay { .. } => json!({"header": proof}),
            Self::Deploy { .. } => json!({"answer": DeployAnswer::schema()}),
            Self::ProductsOf => json!({"header": portal, "query": {ORGANIZATION: "id"}}),
            Self::NamedAct { .. } => json!({"answer": NamedActAnswer::schema()}),
            Self::NamedUnit { .. } => json!({"answer": NamedUnitAnswer::schema()}),
            Self::NodeMembers { .. } => json!({"header": proof, "answer": MembersAnswer::schema()}),
            Self::UnitsOf { .. } => json!({"header": proof, "query": {KIND: "the kind's name, percent-encoded", LIMIT: format!("{}; with it or after, the answer is one page", page_limit("how many units a page holds", PAGE_ENTRIES)), AFTER: "the next a page before gave"}, "answer": UnitsAnswer::schema(), "page": UnitsPageAnswer::schema()}),
            Self::UnitsCount { .. } => json!({"header": proof, "query": {KIND: "the kind's name, percent-encoded; every kind when left out"}, "answer": UnitCountsAnswer::schema()}),
            Self::UnitVersions { .. } => json!({"header": proof, "answer": VersionsAnswer::schema()}),
            Self::Kinds { .. } => json!({"header": proof, "answer": KindsAnswer::schema()}),
            Self::Heads { .. } => json!({"header": proof, "answer": HeadAnswer::schema()}),
            Self::KindDeclaring { .. } => json!({"header": proof, "answer": DeclaringAnswer::schema()}),
            Self::Place { .. } => json!({"header": proof, "answer": PlaceAnswer::schema()}),
            Self::NewKey { .. } => json!({"header": portal, "answer": NewKeyAnswer::schema()}),
            Self::KeysOf { .. } => json!({"header": portal, "answer": KeysAnswer::schema()}),
            Self::EndKey { .. } => json!({"header": portal, "answer": KeyAnswer::schema()}),
            Self::Delete { .. } | Self::AdminDelete { .. } => json!({"header": portal, "answer": DeleteAnswer::schema()}),
            Self::AdminRollback { .. } => json!({"header": portal, "answer": crate::platform::RollbackAnswer::schema()}),
            Self::Usage { .. } => json!({"header": proof, "answer": UsageAnswer::schema()}),
            Self::ActsList { .. } => json!({"header": proof, "query": {AGENT_FILTER: "an agent id", CODE_FILTER: "a refusal code", FROM_FILTER: "an ISO 8601 UTC time", TO_FILTER: "an ISO 8601 UTC time", LIMIT: page_limit("how many acts the page holds", PAGE_ENTRIES), AFTER: "the next a page before gave"}, "answer": ActsAnswer::schema()}),
            Self::ActsCount { .. } => json!({"header": proof, "query": {FROM_FILTER: "an ISO 8601 UTC time, the window's first second", TO_FILTER: "an ISO 8601 UTC time, the window's last second"}, "answer": ActsCountAnswer::schema()}),
            Self::WebhooksList { .. } => json!({"header": proof, "answer": WebhooksAnswer::schema()}),
            Self::WebhookAdd { .. } | Self::WebhookEnable { .. } => json!({"header": proof, "answer": WebhookAnswer::schema()}),
            Self::ReadinessList { .. } => json!({"header": proof, "answer": ReadinessRunsAnswer::schema()}),
            Self::ReadinessAdd { .. } => json!({"header": proof, "answer": ReadinessRunAnswer::schema()}),
            Self::ExportAdd { .. } => json!({"header": proof, "answer": ExportAnswer::schema()}),
            Self::ExportDump { .. } => json!({"header": proof, "query": {FORMAT: "the dump's format: 1, or left out, the dump to plain Postgres; 2, the dump and the wall's signed history through the same act"}, "answer": ExportDumpAnswer::schema()}),
            Self::VerifyAdd { .. } => json!({"header": proof, "answer": VerifyAnswer::schema()}),
            Self::Deploys { .. } => json!({"header": proof, "answer": DeploysAnswer::schema()}),
            Self::Telemetry { .. } => json!({"header": proof, "answer": TelemetryAnswer::schema()}),
            Self::FrontTelemetry => json!({"header": portal, "answer": TelemetryAnswer::schema()}),
            Self::Invited { .. } => json!({"header": portal, "answer": InvitedAnswer::schema()}),
            Self::Rename { .. } => json!({"header": portal, "answer": RenameAnswer::schema()}),
            Self::Stop { .. } | Self::AdminStop { .. } => json!({"header": portal, "answer": StopAnswer::schema()}),
            Self::Restore { .. } | Self::AdminRestore { .. } => json!({"header": portal, "answer": RestoreAnswer::schema()}),
            Self::RemoveMember { .. } => json!({"header": portal, "answer": RemovedAnswer::schema()}),
            Self::AgentKeys { .. } => json!({"header": proof, "answer": AgentKeysAnswer::schema()}),
            Self::UnitNodes { .. } => json!({"header": proof, "query": {LIMIT: page_limit("how many nodes the page holds", PAGE_ENTRIES), AFTER: "the next a page before gave"}, "answer": UnitNodesAnswer::schema()}),
            Self::Grants { .. } => json!({"header": proof, "query": {LIMIT: page_limit("how many grants the page holds", PAGE_ENTRIES), AFTER: "the next a page before gave"}, "answer": GrantsAnswer::schema()}),
            Self::KindVersions { .. } => json!({"header": proof, "query": {LIMIT: page_limit("how many versions the page holds", PAGE_ENTRIES), AFTER: "the next a page before gave"}, "answer": KindVersionsAnswer::schema()}),
            Self::Operations => json!({"header": portal, "query": {FROM_FILTER: "an ISO 8601 UTC time, the window's first second", TO_FILTER: "an ISO 8601 UTC time, the window's last second", LIMIT: page_limit("how many environments the page holds", OPERATIONS_PAGE_ENVIRONMENTS), AFTER: "the next a page before gave"}, "answer": OperationsAnswer::schema()}),
            Self::TokenKeyAdd { .. } | Self::TokenKeySettings { .. } => json!({"header": proof, "answer": TokenKeyAnswer::schema()}),
            Self::TokenKeys { .. } => json!({"header": proof, "answer": TokenKeysAnswer::schema()}),
            Self::SignIn { .. } => json!({"header": {ORIGIN_HEADER: "the page's origin, as a browser sends it"}, "answer": SignedInAnswer::schema()}),
            Self::Statement { .. } => json!({"header": proof, "query": {MEASURE_FILTER: "a measure id", FROM_FILTER: "an ISO 8601 UTC time", TO_FILTER: "an ISO 8601 UTC time"}, "answer": StatementAnswer::schema()}),
            Self::AsOf { .. } => json!({"header": proof, "query": {AT_FILTER: "an ISO 8601 UTC time"}, "answer": AsOfAnswer::schema()}),
            Self::Dated { .. } => json!({"header": proof, "query": {DATE_FILTER: "an ISO 8601 UTC time"}, "answer": DatedAnswer::schema()}),
            Self::Graph { .. } => json!({"header": proof, "answer": "the tree answered at one head of the wall: {root, most_rows}"}),
            Self::EffectReserve { .. } | Self::EffectConfirm { .. } | Self::EffectRelease { .. } | Self::EffectReconcile { .. } => {
                json!({"header": proof, "answer": EffectAnswerBody::schema()})
            }
        }
    }

    /// The route as the contract shows it: its method, its path, its listed body and what else it carries; a route of a wall under the wall's product, with the
    /// header that names it.
    pub(super) fn shown(&self) -> Value {
        let listed = self.path();
        let (path, mut header) = match under_product(&listed) {
            Some(path) => (path, json!({PRODUCT_HEADER: "the product's id, the one the path names"})),
            None => (listed, json!({})),
        };
        let mut shown = json!({"method": self.method(), "path": path});
        if let (Value::Object(fields), Value::Object(headers), Value::Object(carried)) = (&mut shown, &mut header, self.carried()) {
            if let Some(body) = self.body() {
                let _none = fields.insert(String::from("body"), body);
            }
            for (name, value) in carried {
                match value {
                    Value::Object(own) if name == "header" => headers.extend(own),
                    Value::Object(_) | Value::Array(_) | Value::String(_) | Value::Number(_) | Value::Bool(_) | Value::Null => {
                        let _none = fields.insert(name, value);
                    }
                }
            }
            if !headers.is_empty() {
                let _none = fields.insert(String::from("header"), Value::Object(std::mem::take(headers)));
            }
        }
        shown
    }
}
