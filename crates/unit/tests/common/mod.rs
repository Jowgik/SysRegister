//! What every test file of this crate shares: the one way a kind version is read back from what an act declared, through the shelf's
//! door `Shelf::restored_from` (`Version::stored` is private to the crate).

use base::id;
use unit::refusal::Refusal;
use unit::shelf::{Body, Shelf, Version};

/// The version of class number `class`, named `name` at `version`, read back from `body`, as a wall's history reads it.
///
/// # Errors
/// What `Shelf::restored_from` refuses: a class that is not this body's, a name, a version or a body it refuses.
pub(crate) fn read<B: Body>(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Version<B>, Refusal> {
    let shelf = Shelf::<B>::restored_from(id::issue(), &[(class, name.to_owned(), version, body.to_vec())])?;
    shelf.in_force(name).cloned().ok_or(Refusal::VersionGap)
}
