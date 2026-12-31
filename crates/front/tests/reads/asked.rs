//! What the tests of the contract 21 reads share: a read whose claim signs the request's method and target, and the parts of an answer by
//! their names.

use crate::setup::Ask;
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::Value;
use support::failure::Failure;

/// The read `asked` of `wall` at `route` under the wall's path, its query with it, the claim signing the method and the whole target.
pub(crate) fn request(wall: Uuid, route: &str, asked: Asked) -> Result<Ask, Failure> {
    let path = format!("/v1/walls/{wall}/{route}");
    let hash = asked.request(wall, "GET", &path, &[])?;
    Ok(Ask::signing(wall, path, hash))
}

/// The field `name` of `value`.
pub(crate) fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

/// The text field `name` of `value`.
pub(crate) fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?.as_str().ok_or_else(|| Failure::missing("text", value).within(name))
}

/// The list field `name` of `value`.
pub(crate) fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    field(value, name)?.as_array().ok_or_else(|| Failure::missing("list", value).within(name))
}

/// The text field `name` of each entry of `entries`, in order.
pub(crate) fn texts(entries: &[Value], name: &str) -> Result<Vec<String>, Failure> {
    entries.iter().map(|entry| text(entry, name).map(String::from)).collect()
}
