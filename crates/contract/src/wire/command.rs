//! Reads a signed command from its base64 text.

use crate::refusal::Refusal;
use crate::wire::encoding::bytes;
use engine::command::Command;

pub fn command(text: &str) -> Result<Command, Refusal> {
    Command::decode(&bytes(text)?).map_err(Refusal::Malformed)
}
