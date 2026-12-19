//! What the node atom reads of a fact it states.

use base::fact::FactValue;
use base::id::Uuid;

/// What the node atom reads of a fact it states: its attribute and its value. A node takes its facts only as a type that is
/// `Checked`, and the writer instantiates the node atom with its own checked fact, made only by its declaration check. The
/// trait reads; it has no maker, so implementing it makes no value of the writer's type.
pub trait Checked {
    /// The attribute the fact is stated under.
    fn attribute(&self) -> Uuid;

    /// The value it states.
    fn value(&self) -> &FactValue;
}
