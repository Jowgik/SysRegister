//! Says what a field of a wire type holds.

mod schema;

use serde_json::Value;

/// What a field of a wire type holds, as the contract names it: the one list of words a field's place is filled with.
#[derive(Debug, Clone)]
pub enum Kind {
    /// The text of a version 7 id.
    Id,
    /// A yes or no, and what it says.
    Flag(&'static str),
    /// A yes or no the body may leave out, and what it says.
    OptionalFlag(&'static str),
    /// Any number of another wire type, by its schema.
    List(fn() -> Value),
    /// Text, and what it holds.
    Text(&'static str),
    /// Text that is null when there is none, and what it holds.
    OptionalText(&'static str),
    /// Bytes as base64 text, and what they are.
    Base64(&'static str),
    /// Bytes as base64 text that an answer leaves out when there are none, and what they are.
    OptionalBase64(&'static str),
    /// Any number of byte strings, each as base64 text, and what each is.
    Base64List(&'static str),
    /// A whole number, and what it counts.
    Integer(&'static str),
    /// A whole number an answer leaves out when there is none, and what it counts.
    OptionalInteger(&'static str),
    /// A number that is null when there is none, and what it counts.
    OptionalNumber(&'static str),
    /// Any number of texts, and what each holds.
    TextList(&'static str),
    /// Any number of ids, and what each names.
    IdList(&'static str),
    /// Another wire type, by its schema.
    Object(fn() -> Value),
    /// Another wire type the body may leave out, by its schema.
    Optional(fn() -> Value),
    /// The text of a version 7 id the body may leave out, and what it names.
    OptionalId(&'static str),
    /// JSON in a shape a definitions file writes, and what it holds.
    Json(&'static str),
}
