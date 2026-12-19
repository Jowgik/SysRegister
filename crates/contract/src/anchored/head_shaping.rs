//! Shapes a signed head as its answer.

use crate::anchored::head::HeadAnswer;
use crate::wire::base64;
use seal::head::SignedHead;

impl HeadAnswer {
    /// The signed head `head`.
    #[must_use]
    pub fn of(head: &SignedHead) -> Self {
        Self { wall: head.head().wall().to_string(), number: head.head().sequence(), head: base64(&head.head().head()), signature: base64(&head.signature()) }
    }
}
