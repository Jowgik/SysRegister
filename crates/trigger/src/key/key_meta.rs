//! What a key's begin act records about the key: who ordered it, its name, its reason, its tag and its role.

use super::role::Role;
use super::tag::{META_LONGEST, Tag};
use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::Field;

/// The metadata every secret key is made with (founder, 2026-12-29: "all keys must have name and reason assigned to them,
/// maybe id too, one from us and one from them - merged. we keep all tracked"; "each secret key is made for one named person or
/// service and signs as that actor's own agent, with its begin act recording who ordered it, the key's name, its tag and its
/// reason."). The key's own id is the key row's; who ordered it is the developer's id beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMeta {
    ordered_by: Uuid,
    name: String,
    reason: String,
    tag: Tag,
    role: Role,
}

impl KeyMeta {
    /// The metadata of a key ordered by `ordered_by`, named `name`, for `reason`, with `tag` and `role`. No role may be empty;
    /// the erase role alone is refused (founder, 2026-12-29: "we shouldn't give a key for it. any key that has read-write can do
    /// erase").
    ///
    /// # Errors
    /// `KeyNameMissing` or `KeyReasonMissing` when either is blank; `KeyTagMissing` or `KeyRoleMissing` by the tag or role;
    /// `KeyMetaTooLong` when a text is longer than `META_LONGEST` bytes; `KeyEraseRoleAlone` for the erase role alone;
    /// `TextHoldsNul` when a text holds a NUL character.
    pub fn new(ordered_by: Uuid, name: &str, reason: &str, tag: &str, role: &str) -> Result<Self, Refusal> {
        let name = text(name, Refusal::KeyNameMissing)?;
        let reason = text(reason, Refusal::KeyReasonMissing)?;
        let tag = Tag::parse(tag)?;
        let role = Role::parse(role)?;
        if role.is_erase_alone() {
            return Err(Refusal::KeyEraseRoleAlone);
        }
        Ok(Self { ordered_by, name, reason, tag, role })
    }

    /// The metadata as a stored row holds it, each text already read: the same checks as `new`.
    ///
    /// # Errors
    /// As `new`.
    pub fn restored(ordered_by: Uuid, name: &str, reason: &str, tag: &str, role: &str) -> Result<Self, Refusal> {
        Self::new(ordered_by, name, reason, tag, role)
    }

    /// Who ordered the key: the developer's id.
    #[must_use]
    pub const fn ordered_by(&self) -> Uuid {
        self.ordered_by
    }

    /// The key's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Why the key was made.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// What the key's actor is.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }

    /// What the key's agent may do.
    #[must_use]
    pub const fn role(&self) -> &Role {
        &self.role
    }

    /// The metadata as fields of a command's hash, in their fixed order: who ordered it, its name, its reason, its tag and its
    /// role. Every field is named, with no rest pattern.
    #[must_use]
    pub fn fields(&self) -> [Field<'_>; 5] {
        let Self { ordered_by, name, reason, tag, role } = self;
        [Field::Id(*ordered_by), Field::Text(name.as_str().into()), Field::Text(reason.as_str().into()), Field::Text(tag.word().into()), Field::Text(role.word().into())]
    }
}

/// One text of the metadata held to its one check.
fn text(stated: &str, missing: Refusal) -> Result<String, Refusal> {
    if base::blank::is_blank(stated) {
        return Err(missing);
    }
    if stated.len() > META_LONGEST {
        return Err(Refusal::KeyMetaTooLong);
    }
    let _column = base::text::column(stated)?;
    Ok(stated.to_owned())
}
