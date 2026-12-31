//! Shows a field as the contract does.

use crate::wire::field::Kind;
use serde_json::{Value, json};

impl Kind {
    /// The field as the contract shows it.
    #[must_use]
    pub fn schema(self) -> Value {
        match self {
            Self::Id => json!({"type": "id"}),
            Self::Flag(says) => json!({"type": "flag", "says": says}),
            Self::OptionalFlag(says) => json!({"type": "flag", "optional": true, "says": says}),
            Self::List(schema) => json!({"type": "list", "of": {"type": "object", "fields": schema()}}),
            Self::Text(holds) => json!({"type": "text", "holds": holds}),
            Self::OptionalText(holds) => json!({"type": "text", "nullable": true, "holds": holds}),
            Self::Base64(holds) => json!({"type": "base64", "holds": holds}),
            Self::OptionalInteger(counts) => json!({"type": "integer", "optional": true, "counts": counts}),
            Self::OptionalNumber(counts) => json!({"type": "number", "nullable": true, "counts": counts}),
            Self::TextList(holds) => json!({"type": "list", "of": {"type": "text", "holds": holds}}),
            Self::IdList(names) => json!({"type": "list", "of": {"type": "id", "names": names}}),
            Self::OptionalBase64(holds) => json!({"type": "base64", "optional": true, "holds": holds}),
            Self::Base64List(holds) => json!({"type": "list", "of": {"type": "base64", "holds": holds}}),
            Self::Integer(counts) => json!({"type": "integer", "counts": counts}),
            Self::Object(schema) => json!({"type": "object", "fields": schema()}),
            Self::Optional(schema) => json!({"type": "object", "optional": true, "fields": schema()}),
            Self::OptionalId(names) => json!({"type": "id", "optional": true, "names": names}),
            Self::Json(holds) => json!({"type": "json", "holds": holds}),
        }
    }
}
