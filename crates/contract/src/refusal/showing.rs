//! Shows a refusal as its reply's body.

use crate::refusal::Refusal;
use engine::refusal::{Refusal as EngineRefusal, Unfounded};
use engine::words::Said;

impl Refusal {
    /// The reply body of the refusal: its code, the words and the next step of the unit that owns the code when that unit writes them,
    /// and for the definitions file the line and the field.
    #[must_use]
    pub fn shown(&self) -> serde_json::Value {
        let mut shown = match self.words() {
            Said::Own(words) => serde_json::json!({"code": self.code(), "class": self.class().word(), "says": words.says(), "next": words.next()}),
            Said::Unsaid => serde_json::json!({"code": self.code(), "class": self.class().word()}),
        };
        if let serde_json::Value::Object(fields) = &mut shown {
            if let Some(cause) = self.cause() {
                let _none = fields.insert(String::from("cause"), cause);
            }
            if let Self::Definitions(refused) = self {
                let _none = fields.insert(String::from("line"), serde_json::json!(refused.line()));
                let _none = fields.insert(String::from("field"), serde_json::json!(refused.field()));
            }
        }
        shown
    }

    /// The inner cause a refusal that wraps one carries, typed as the reply shows it, so a developer is told why and not only that the
    /// engine refused: a founding refused or unproven (`kind` and the inner code), a writer that stopped on a refusal (that refusal's code
    /// and its own cause), rows that could not be read (each row's). A refusal that wraps none shows none. Fields only: `code` is kept.
    fn cause(&self) -> Option<serde_json::Value> {
        match self {
            Self::Engine(refusal) => Self::engine_cause(refusal),
            Self::WebhookAddress(refused) => Some(serde_json::json!({"kind": "webhook_address", "fault": refused.word()})),
            Self::Service(service) => service.cause(),
            Self::ProductStopped | Self::ProductNotStopped | Self::OrganizationUnknown | Self::MemberUnknown | Self::MemberHoldsKeys | Self::MemberRemoved | Self::ProductNameHeld | Self::AdministrationMissing | Self::ReadUnadministered | Self::Unit(_) | Self::Trigger(_) | Self::Malformed(_) | Self::Kind(_) | Self::Refused(_) | Self::Repeated(_) | Self::Declaration(_) | Self::Node(_) | Self::Record(_) | Self::Body(_) | Self::Definitions(_) | Self::BodyUnread | Self::BodyTooLong | Self::BodyNotJson | Self::NotBase64 | Self::RouteUnknown | Self::WallUnknown | Self::ClaimOutsideWindow | Self::RequestsOverLimit | Self::StorageOverLimit | Self::EnvironmentUnknown | Self::ClockBeforeEpoch | Self::ClockBeyondRange | Self::KeyNameUnmade | Self::TransactionUnknown | Self::ProofMissing | Self::DeveloperNotStarted | Self::SecondFactorRequired | Self::ProductUnknown | Self::WallOfAnotherEnvironment | Self::ReplayUnmade | Self::RandomUnread | Self::ReplayDatabase(_) | Self::TimeBeyondRange | Self::OrganizationUnnamed | Self::HashNotThirtyTwoBytes | Self::NodeUnknown | Self::KindUnnamed | Self::UnitUnknown | Self::FactOutsideVersion | Self::KindUnknown | Self::NumberNotWhole | Self::HeadUnknown | Self::ActionUnknown | Self::TargetUnknown | Self::DeployWallForeign | Self::StepUnknown | Self::ProductLiveHeld | Self::WallKeyHalf | Self::WallFoundedLater | Self::ProductKeysUnheld | Self::SecretUnread | Self::QueryFactNotInKind | Self::QueryFactSensitive | Self::QueryValueWrong | Self::QueryLimitOutside | Self::QueryCursorUnread | Self::QueryContainsNotText | Self::PlatformUnreadable |Self::PlatformSecretUnopened(_) | Self::PlatformSecretMalformed | Self::PlatformKeyMissing | Self::CarriedIdsNotTwo | Self::ProductCarriedWithoutProject | Self::WallsWithoutProject | Self::CarriedIdsTaken | Self::ProductIdHeld | Self::ProductNotOwned | Self::ProductNotActive | Self::ProductWallOwnKeyed | Self::GateFull | Self::GateRequestSlow | Self::GateRequestCut | Self::GateRequestTooLong | Self::GateRequestMalformed | Self::GateRequestUnread | Self::GateProofUnproven | Self::GateWakeTimedOut | Self::GateNotOnHost | Self::GateWakeFailed | Self::GateFrontUnreached | Self::GateFrontUnwritten | Self::TokenKeyUnknown | Self::OriginMissing | Self::OriginNotAllowed | Self::TokenMalformed | Self::TokenAlgorithmRefused | Self::IssuerNotTrusted | Self::AudienceWrong | Self::IssuerKeysUnread | Self::IssuerKeyUnknown | Self::IssuerKeyWrongType | Self::TokenSignatureFails | Self::TokenExpired | Self::TokenNotYetValid | Self::TokenNonceWrong | Self::TokenSubjectMissing | Self::DeviceKeyMalformed | Self::IssuerDiscoveryNotHttps | Self::BodySlow | Self::GraphKindUndeclared | Self::GraphFactUndeclared | Self::GraphHopUndeclared | Self::GraphOverCeiling | Self::ProductHeaderMissing | Self::ProductHeaderMismatch | Self::WallOfAnotherProduct | Self::WebhookUnknown | Self::TokenKeyKindUnfit | Self::TokenKeyNotStanding | Self::DeviceKeyUsed | Self::DeviceGrantNotHeld | Self::TokenKeyHeld => None,
        }
    }

    /// The cause an engine refusal wraps, when it wraps one.
    fn engine_cause(refusal: &EngineRefusal) -> Option<serde_json::Value> {
        if let EngineRefusal::FoundingNotApplied(why) = refusal {
            return Some(match why {
                Unfounded::Refused(cause) => serde_json::json!({"kind": "refused", "code": cause.code()}),
                Unfounded::Unproven(unproven) => serde_json::json!({"kind": "unproven", "code": unproven.code()}),
            });
        }
        if let EngineRefusal::WriterStopped(inner) = refusal {
            return Some(match Self::engine_cause(inner) {
                Some(deeper) => serde_json::json!({"kind": "writer_stopped", "code": inner.code(), "cause": deeper}),
                None => serde_json::json!({"kind": "writer_stopped", "code": inner.code()}),
            });
        }
        if let EngineRefusal::RowsUnreadable(rows) = refusal {
            let each: Vec<serde_json::Value> = rows.iter().map(|row| serde_json::json!({"code": row.code()})).collect();
            return Some(serde_json::json!({"kind": "rows_unreadable", "rows": each}));
        }
        None
    }
}
