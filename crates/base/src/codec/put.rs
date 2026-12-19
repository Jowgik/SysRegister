//! The writing of a body's parts onto its bytes.

use crate::id::Uuid;

/// A count is written as the 8 bytes of a `usize`: proven 8 bytes wide when this crate compiles (an array of 8 against one of
/// `usize`'s width), so a body reads back on every machine that builds the engine the same as where it was written.
const _: [(); 8] = [(); size_of::<usize>()];

/// Writing a body's parts onto its bytes.
pub trait Put {
    /// Bytes, with their count.
    fn bytes(&mut self, content: &[u8]);

    /// A name, as its UTF-8 bytes with their count.
    fn text(&mut self, text: &str) {
        self.bytes(text.as_bytes());
    }

    /// A whole number.
    fn number(&mut self, number: i64);

    /// A count of what follows.
    fn count(&mut self, count: usize);

    /// An id.
    fn id(&mut self, id: Uuid);

    /// A yes or a no.
    fn yes_no(&mut self, yes: bool);
}

impl Put for Vec<u8> {
    fn bytes(&mut self, content: &[u8]) {
        self.count(content.len());
        self.extend_from_slice(content);
    }

    fn number(&mut self, number: i64) {
        self.extend_from_slice(&number.to_be_bytes());
    }

    fn count(&mut self, count: usize) {
        self.extend_from_slice(&count.to_be_bytes());
    }

    fn id(&mut self, id: Uuid) {
        self.extend_from_slice(id.as_bytes());
    }

    fn yes_no(&mut self, yes: bool) {
        self.push(u8::from(yes));
    }
}
