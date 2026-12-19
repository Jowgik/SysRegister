//! The leaf a row's tag is made over.

use base::leaf::{Domain, Field};
use base::refusal::Refusal;
use sea_query::Value;

/// The leaf of a row as its insert states it: the statement's text, which names the table and the columns, and every value
/// but the last, which is the tag's own slot. The one formula of a row's leaf, read by the engine when it writes a row and when
/// it reads one back.
///
/// # Errors
/// `StoredKindMismatch` for a value of a kind the store does not hold; `FieldTooLong` for a field longer than 4,294,967,295
/// bytes.
pub fn row_leaf(sql: &str, values: &[Value]) -> Result<[u8; 32], Refusal> {
    let mut fields = vec![Field::Text(sql.into())];
    for value in values {
        fields.push(match value {
            Value::Bool(Some(flag)) => Field::Flag(*flag),
            Value::BigInt(Some(number)) => Field::Int(*number),
            Value::String(Some(text)) => Field::Text(text.as_str().into()),
            Value::Bytes(Some(bytes)) => Field::Bytes(bytes.as_slice().into()),
            Value::Bool(None) | Value::BigInt(None) | Value::String(None) | Value::Bytes(None) => Field::Absent,
            Value::TinyInt(_)
            | Value::SmallInt(_)
            | Value::Int(_)
            | Value::TinyUnsigned(_)
            | Value::SmallUnsigned(_)
            | Value::Unsigned(_)
            | Value::BigUnsigned(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::Enum(_)
            | Value::Char(_) => return Err(Refusal::StoredKindMismatch),
        });
    }
    Domain::Row.leaf(&fields)
}
