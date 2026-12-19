//! Whether a units request asks for a page.

/// Whether a units request with a query is a page of this route: it names `limit` or `after` and no `query`, which the units query
/// (`query::QueryRead`) reads.
#[must_use]
pub fn paged(query: &str) -> bool {
    let keys: Vec<&str> = query.split('&').filter_map(|pair| pair.split_once('=').map(|(key, _value)| key)).collect();
    !keys.contains(&crate::query::QUERY) && (keys.contains(&"limit") || keys.contains(&"after"))
}
