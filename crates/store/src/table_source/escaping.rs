//! Escapes text for a string literal.

/// `text` as a string literal's body: its backslashes then its quotes escaped.
pub(super) fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}
