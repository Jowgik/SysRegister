//! A route as the contract shows it.

use super::{AFTER, AGENT_FILTER, AT_FILTER, CODE_FILTER, DATE_FILTER, FROM_FILTER, LIMIT, MEASURE_FILTER, ORIGIN_HEADER, PROOF_HEADER, Route, TO_FILTER};
use crate::byname::{NamedActAnswer, NamedActBody, NamedReadBody, NamedUnitAnswer};
use crate::deploy::{DeployAnswer, DeployBody};
use crate::deploys::DeploysAnswer;
use crate::grants::GrantsAnswer;
use crate::keeper::{DeleteAnswer, DeleteBody, EndKeyBody, KeyAnswer, KeysAnswer, NewKeyAnswer, NewKeyBody};
use crate::keys::PlaceAnswer;
use crate::kinds::{KindVersionsAnswer, KindsAnswer};
use crate::operations::OperationsAnswer;
use crate::ops::{ExportAnswer, ReadinessBody, ReadinessRunAnswer, ReadinessRunsAnswer, VerifyAnswer, VerifyBody, WebhookAnswer, WebhookBody, WebhooksAnswer};
use crate::outcome::OutcomeAnswer;
use crate::telemetry::TelemetryAnswer;
use crate::agents::AgentKeysAnswer;
use crate::platform::{InvitedAnswer, InvitedBody, OrderBody, RemovedAnswer, RenameAnswer, RenameBody, RestoreAnswer, StopAnswer};
use contract::acts::{ActsAnswer, ActsCountAnswer};
use contract::anchored::{DeclaringAnswer, HeadAnswer};
use contract::answer::{MembersAnswer, UnitNodesAnswer, UnitsAnswer, UsageAnswer, VersionsAnswer};
use contract::customer::{AsOfAnswer, DatedAnswer, StatementAnswer};
use contract::export::{ExportDumpAnswer, FORMAT};
use contract::token::{AppUsersBody, SignInBody, SignedInAnswer, TokenKeyAnswer, TokenKeysAnswer};
use contract::units::{UnitCountsAnswer, UnitsPageAnswer};
use contract::wire::{ActBody, FoundationBody, FoundingBody, KIND, LiveBody, MemberBody, ORGANIZATION, ProductBody, ReadBody, Start};
use serde_json::{Value, json};

impl Route<'_> {
    /// What the route carries besides its path: its query, its header and its body, as the contract shows them.
    fn carried(&self) -> Value {
        let (proof, portal) = (json!({PROOF_HEADER: "proof"}), json!({PROOF_HEADER: "portal proof over the request"}));
        match self {
            Self::Contract | Self::Platform => json!({}),
            Self::Walls => json!({"header": portal, "body": FoundationBody::schema()}),
            Self::Founding { .. } => json!({"header": portal, "body": FoundingBody::schema()}),
            Self::Acts { .. } => json!({"body": ActBody::schema()}),
            Self::Reads { .. } => json!({"body": ReadBody::schema()}),
            Self::Outcome { .. } => json!({"header": proof, "answer": OutcomeAnswer::schema()}),
            Self::Replay { .. } => json!({"header": proof}),
            Self::Deploy { .. } => json!({"body": DeployBody::schema(), "answer": DeployAnswer::schema()}),
            Self::Developer => json!({"header": portal, "body": Start::schema()}),
            Self::Products => json!({"header": portal, "body": ProductBody::schema()}),
            Self::ProductsOf => json!({"header": portal, "query": {ORGANIZATION: "id"}}),
            Self::Members { .. } => json!({"header": portal, "body": MemberBody::schema()}),
            Self::NamedAct { .. } => json!({"body": NamedActBody::schema(), "answer": NamedActAnswer::schema()}),
            Self::NamedUnit { .. } => json!({"body": NamedReadBody::schema(), "answer": NamedUnitAnswer::schema()}),
            Self::Live { .. } => json!({"header": portal, "body": LiveBody::schema()}),
            Self::NodeMembers { .. } => json!({"header": proof, "answer": MembersAnswer::schema()}),
            Self::UnitsOf { .. } => json!({"header": proof, "query": {KIND: "the kind's name, percent-encoded", LIMIT: "how many units a page holds, 1 to 100, 100 when left out; with it or after, the answer is one page", AFTER: "the next a page before gave"}, "answer": UnitsAnswer::schema(), "page": UnitsPageAnswer::schema()}),
            Self::UnitsCount { .. } => json!({"header": proof, "query": {KIND: "the kind's name, percent-encoded; every kind when left out"}, "answer": UnitCountsAnswer::schema()}),
            Self::UnitVersions { .. } => json!({"header": proof, "answer": VersionsAnswer::schema()}),
            Self::Kinds { .. } => json!({"header": proof, "answer": KindsAnswer::schema()}),
            Self::Heads { .. } => json!({"header": proof, "answer": HeadAnswer::schema()}),
            Self::KindDeclaring { .. } => json!({"header": proof, "answer": DeclaringAnswer::schema()}),
            Self::Place { .. } => json!({"header": proof, "answer": PlaceAnswer::schema()}),
            Self::NewKey { .. } => json!({"header": portal, "body": NewKeyBody::schema(), "answer": NewKeyAnswer::schema()}),
            Self::KeysOf { .. } => json!({"header": portal, "answer": KeysAnswer::schema()}),
            Self::EndKey { .. } => json!({"header": portal, "body": EndKeyBody::schema(), "answer": KeyAnswer::schema()}),
            Self::Delete { .. } => json!({"header": portal, "body": DeleteBody::schema(), "answer": DeleteAnswer::schema()}),
            Self::Usage { .. } => json!({"header": proof, "answer": UsageAnswer::schema()}),
            Self::ActsList { .. } => json!({"header": proof, "query": {AGENT_FILTER: "an agent id", CODE_FILTER: "a refusal code", FROM_FILTER: "an ISO 8601 UTC time", TO_FILTER: "an ISO 8601 UTC time", LIMIT: "how many acts the page holds, 1 to 100, 100 when left out", AFTER: "the next a page before gave"}, "answer": ActsAnswer::schema()}),
            Self::ActsCount { .. } => json!({"header": proof, "query": {FROM_FILTER: "an ISO 8601 UTC time, the window's first second", TO_FILTER: "an ISO 8601 UTC time, the window's last second"}, "answer": ActsCountAnswer::schema()}),
            Self::WebhooksList { .. } => json!({"header": proof, "answer": WebhooksAnswer::schema()}),
            Self::WebhookAdd { .. } => json!({"header": proof, "body": WebhookBody::schema(), "answer": WebhookAnswer::schema()}),
            Self::ReadinessList { .. } => json!({"header": proof, "answer": ReadinessRunsAnswer::schema()}),
            Self::ReadinessAdd { .. } => json!({"header": proof, "body": ReadinessBody::schema(), "answer": ReadinessRunAnswer::schema()}),
            Self::ExportAdd { .. } => json!({"header": proof, "body": json!({}), "answer": ExportAnswer::schema()}),
            Self::ExportDump { .. } => json!({"header": proof, "query": {FORMAT: "the dump's format: 1, or left out, the dump to plain Postgres; 2, the dump and the wall's signed history through the same act"}, "answer": ExportDumpAnswer::schema()}),
            Self::VerifyAdd { .. } => json!({"header": proof, "body": VerifyBody::schema(), "answer": VerifyAnswer::schema()}),
            Self::Deploys { .. } => json!({"header": proof, "answer": DeploysAnswer::schema()}),
            Self::Telemetry { .. } => json!({"header": proof, "answer": TelemetryAnswer::schema()}),
            Self::FrontTelemetry => json!({"header": portal, "answer": TelemetryAnswer::schema()}),
            Self::Invited { .. } => json!({"header": portal, "body": InvitedBody::schema(), "answer": InvitedAnswer::schema()}),
            Self::Rename { .. } => json!({"header": portal, "body": RenameBody::schema(), "answer": RenameAnswer::schema()}),
            Self::Stop { .. } => json!({"header": portal, "body": OrderBody::schema(), "answer": StopAnswer::schema()}),
            Self::Restore { .. } => json!({"header": portal, "body": OrderBody::schema(), "answer": RestoreAnswer::schema()}),
            Self::RemoveMember { .. } => json!({"header": portal, "body": OrderBody::schema(), "answer": RemovedAnswer::schema()}),
            Self::AgentKeys { .. } => json!({"header": proof, "answer": AgentKeysAnswer::schema()}),
            Self::UnitNodes { .. } => json!({"header": proof, "query": {LIMIT: "how many nodes the page holds, 1 to 100, 100 when left out", AFTER: "the next a page before gave"}, "answer": UnitNodesAnswer::schema()}),
            Self::Grants { .. } => json!({"header": proof, "query": {LIMIT: "how many grants the page holds, 1 to 100, 100 when left out", AFTER: "the next a page before gave"}, "answer": GrantsAnswer::schema()}),
            Self::KindVersions { .. } => json!({"header": proof, "query": {LIMIT: "how many versions the page holds, 1 to 100, 100 when left out", AFTER: "the next a page before gave"}, "answer": KindVersionsAnswer::schema()}),
            Self::Operations => json!({"header": portal, "query": {FROM_FILTER: "an ISO 8601 UTC time, the window's first second", TO_FILTER: "an ISO 8601 UTC time, the window's last second", LIMIT: "how many environments the page holds, 1 to 100, 20 when left out", AFTER: "the next a page before gave"}, "answer": OperationsAnswer::schema()}),
            Self::TokenKeyAdd { .. } => json!({"header": proof, "body": AppUsersBody::schema(), "answer": TokenKeyAnswer::schema()}),
            Self::TokenKeys { .. } => json!({"header": proof, "answer": TokenKeysAnswer::schema()}),
            Self::SignIn { .. } => json!({"header": {ORIGIN_HEADER: "the page's origin, as a browser sends it"}, "body": SignInBody::schema(), "answer": SignedInAnswer::schema()}),
            Self::Statement { .. } => json!({"header": proof, "query": {MEASURE_FILTER: "a measure id", FROM_FILTER: "an ISO 8601 UTC time", TO_FILTER: "an ISO 8601 UTC time"}, "answer": StatementAnswer::schema()}),
            Self::AsOf { .. } => json!({"header": proof, "query": {AT_FILTER: "an ISO 8601 UTC time"}, "answer": AsOfAnswer::schema()}),
            Self::Dated { .. } => json!({"header": proof, "query": {DATE_FILTER: "an ISO 8601 UTC time"}, "answer": DatedAnswer::schema()}),
        }
    }

    /// The route as the contract shows it: its method, its path and what it carries.
    pub(super) fn shown(&self) -> Value {
        let mut shown = json!({"method": self.method(), "path": self.path()});
        if let (Value::Object(fields), Value::Object(carried)) = (&mut shown, self.carried()) {
            fields.extend(carried);
        }
        shown
    }
}
