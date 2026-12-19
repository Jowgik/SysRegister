// expect: E0599 no method named `stored`
// An outcome's stored text is read and made only inside the unit; no caller names the text of a tag.
pub fn wrong() -> &'static str { transaction::outcome::Tag::Applied.stored() }
