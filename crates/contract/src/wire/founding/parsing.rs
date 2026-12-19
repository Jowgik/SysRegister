//! Reads a founding from its wire form.

use crate::place::KeyIds;
use crate::refusal::Refusal;
use crate::wire::command::command;
use crate::wire::encoding::bytes;
use crate::wire::founding::Founding;
use crate::wire::founding::key_body::KeyBody;
use base::id;
use trigger::key::PublicKey;

impl Founding {
    /// A founding from its command's base64 text and its first key on the wire.
    pub(in crate::wire) fn of_key(text: &str, first: &KeyBody) -> Result<Self, Refusal> {
        let ids = KeyIds::new(id::parse(&first.origin)?, id::parse(&first.id)?, id::parse(&first.agent)?);
        let public = PublicKey::parse(|name| ids.named(name), &bytes(&first.public)?)?;
        Ok(Self { command: command(text)?, key: public })
    }
}
