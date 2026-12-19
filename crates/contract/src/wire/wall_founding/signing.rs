//! Says who signs a wall's founding.

use crate::wire::founding::Founding;

/// Who signs a wall's founding.
#[derive(Debug)]
pub enum Signing {
    /// The developer signed it with a key made on their machine, which the wall holds as its first key.
    Developer(Box<Founding>),
    /// The developer sent no key: the front founds the wall with the product's keeper (`keeper`).
    Front,
}
