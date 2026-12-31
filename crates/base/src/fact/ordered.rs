//! The one order of an atom's facts.

use crate::id::Uuid;
use std::collections::BTreeMap;

/// An attribute stated twice among the facts of one atom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repeated {
    /// Two facts of one attribute.
    Attribute,
}

/// The one order of an atom's facts, its leaf's and its store's: by attribute, each attribute once. A node's statements take
/// it by their fact's attribute.
///
/// # Errors
/// `Repeated::Attribute` when an attribute is stated twice.
pub fn ordered<T>(facts: Vec<T>, attribute: fn(&T) -> Uuid) -> Result<Vec<T>, Repeated> {
    let mut keyed = BTreeMap::new();
    for fact in facts {
        if keyed.insert(attribute(&fact), fact).is_some() {
            return Err(Repeated::Attribute);
        }
    }
    Ok(keyed.into_values().collect())
}
