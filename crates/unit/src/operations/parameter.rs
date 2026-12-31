//! What a call must give for a parameter of an operation.

use crate::operations::parameter_type::ParameterType;
use std::collections::BTreeMap;

/// What a call must give for a parameter of an operation (ADR 0018): a sealed set of cases, matched exhaustively wherever it is read.
/// Every value is the caller's; an argument not given is an absence the declaration names, never a default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parameter {
    /// One argument of this type, in every call.
    Required(ParameterType),
    /// One argument of this type or none: only a step guarded by the parameter reads it.
    Optional(ParameterType),
    /// A list of items, each a group with one value for each of these fields and no other; the list is given in every call and may be
    /// empty.
    List(BTreeMap<String, ParameterType>),
}
