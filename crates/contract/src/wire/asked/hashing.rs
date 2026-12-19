//! Makes the hash a signed read's claim signs.

use crate::wire::asked::Asked;
use base::id::Uuid;
use base::leaf::{Domain, Field};

/// The tag of a read's hash, so a read's proof can never be read as a command's (whose tag is the engine's `jowgik.command.hash.1`).
const READ_TAG: &str = "jowgik.front.read.1";

impl Asked {
    /// The hash a read's claim signs when it asks of `target` by a list of names, in the order asked: the read tag, what it asks, the id
    /// and each name, so a read signed for one list is no read of another.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn listing(self, target: Uuid, names: &[String]) -> Result<[u8; 32], base::refusal::Refusal> {
        let mut fields = vec![Field::Text(READ_TAG.into()), Field::Int(self.number()), Field::Id(target)];
        fields.extend(names.iter().map(|name| Field::Text(name.as_str().into())));
        Domain::Command.leaf(&fields)
    }

    /// The hash a read's claim signs when it asks of `target` at a number: the read tag, what it asks, the id and the number, so a read
    /// signed for one number is no read of another.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn numbered(self, target: Uuid, number: i64) -> Result<[u8; 32], base::refusal::Refusal> {
        Domain::Command.leaf(&[Field::Text(READ_TAG.into()), Field::Int(self.number()), Field::Id(target), Field::Int(number)])
    }

    /// The hash a read's claim signs when it asks of `target` by a name: the read tag, what it asks, the id and the name, so a read
    /// signed for one name is no read of another.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn named(self, target: Uuid, name: &str) -> Result<[u8; 32], base::refusal::Refusal> {
        Domain::Command.leaf(&[Field::Text(READ_TAG.into()), Field::Int(self.number()), Field::Id(target), Field::Text(name.into())])
    }

    /// The hash a read's claim signs: the read tag, what it asks and the id it asks of.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn hash(self, target: Uuid) -> Result<[u8; 32], base::refusal::Refusal> {
        Domain::Command.leaf(&[Field::Text(READ_TAG.into()), Field::Int(self.number()), Field::Id(target)])
    }

    /// The hash a wall operation's proof signs: the read tag, what it asks, the wall, the method, the exact target path
    /// with its query string when present, and the body's exact bytes (an empty slice for GET).
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn request(self, wall: Uuid, method: &str, target: &str, body: &[u8]) -> Result<[u8; 32], base::refusal::Refusal> {
        Domain::Command.leaf(&[
            Field::Text(READ_TAG.into()),
            Field::Int(self.number()),
            Field::Id(wall),
            Field::Text(method.into()),
            Field::Text(target.into()),
            Field::Bytes(body.into()),
        ])
    }
}
