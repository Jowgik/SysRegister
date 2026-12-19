//! What the test files that break a stored body share: the one way a part of a body's bytes is changed, as a row changed outside
//! the engine would be.

/// `body` with the first run of bytes equal to `from` changed to `to`, as `str::replacen` with a count of one changes text; `body`
/// unchanged when no run equals `from`.
pub(crate) fn replaced(body: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let split = |at: usize| Some((body.get(..at)?, body.get(at.checked_add(from.len())?..)?));
    let found = (0..=body.len()).find(|at| at.checked_add(from.len()).and_then(|end| body.get(*at..end)) == Some(from));
    match found.and_then(split) {
        Some((before, after)) => [before, to, after].concat(),
        None => body.to_vec(),
    }
}
