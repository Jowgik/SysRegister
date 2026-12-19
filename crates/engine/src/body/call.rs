//! The call an act makes, on the wire.

use crate::body::operation::OperationBody;
use crate::body::value::ValueBody;
use serde::Deserialize;

/// One argument of a call: the parameter's name and the value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgumentBody {
    pub(super) parameter: String,
    pub(super) value: ValueBody,
}

/// One existing unit handed to a call as the argument of a unit parameter.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandedBody {
    pub(super) parameter: String,
    pub(super) unit: String,
}

/// The call an act makes: an operation kind with the one grant it is signed under, its arguments and the units it is handed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallBody {
    pub(super) name: String,
    pub(super) version: i64,
    pub(super) grant: OperationBody,
    pub(super) arguments: Vec<ArgumentBody>,
    pub(super) units: Vec<HandedBody>,
}

/// What the act calls: no operation kind, or one.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalledBody {
    Nothing,
    Kind(CallBody),
}
