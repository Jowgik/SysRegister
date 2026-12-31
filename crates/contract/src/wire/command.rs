//! Reads a signed command from its base64 text.

use crate::refusal::Refusal;
use crate::wire::encoding::bytes;
use engine::command::Command;

/// The command its base64 text holds.
///
/// # Errors
/// `NotBase64` when the text is not base64; `Malformed` with the caller's own refusal (`Command::decode_sent`) when its bytes are not a
/// command.
pub fn command(text: &str) -> Result<Command, Refusal> {
    Command::decode_sent(&bytes(text)?).map_err(Refusal::Malformed)
}
