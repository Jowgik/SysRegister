//! The reading of a query's pairs.

use contract::refusal::Refusal;
use contract::wire;

/// Each key of a query and its percent-decoded value, in the order sent.
pub(crate) fn pairs(text: Option<&str>) -> Result<Vec<(String, String)>, Refusal> {
    let mut read = Vec::new();
    let Some(asked) = text else { return Ok(read) };
    for pair in asked.split('&') {
        let (key, value) = pair.split_once('=').ok_or(Refusal::QueryValueWrong)?;
        read.push((String::from(key), wire::unescaped(value).map_err(|_bad| Refusal::QueryValueWrong)?));
    }
    Ok(read)
}
