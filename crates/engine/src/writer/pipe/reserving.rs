//! Taking a free connection for a batch.

use super::in_flight::Pipe;
use crate::refusal::Refusal;

impl Pipe {
    /// Take the first free connection, the one with the lowest place, so the others go idle and give theirs back.
    pub(in crate::writer) fn reserve(&mut self) -> Result<usize, Refusal> {
        self.free.pop_first().ok_or(Refusal::WriterCrashed)
    }

    /// Give back a connection that was taken and sent nothing.
    pub(in crate::writer) fn give_back(&mut self, writer: usize) {
        let _was_taken = self.free.insert(writer);
    }
}
