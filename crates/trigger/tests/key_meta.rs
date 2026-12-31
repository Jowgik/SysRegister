//! A key's metadata: its name, reason, tag and role, and the refusals of an empty one, the erase role alone, and the same public
//! bytes for another agent. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use support::failure::Failure;
use trigger::key::{KeyEndRow, KeyMeta, KeyNamed, KeyRow, KeySet, OriginKey, Role, Tag};
use trigger::refusal::Refusal;

fn key(origin: Uuid, agent: Uuid) -> Result<OriginKey, Refusal> {
    OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[9; 32])
}

fn refused(meta: Result<KeyMeta, Refusal>, want: &Refusal, what: &str) -> Result<(), Failure> {
    match meta {
        Err(Refusal::KeyNameMissing) if want == &Refusal::KeyNameMissing => Ok(()),
        Err(Refusal::KeyReasonMissing) if want == &Refusal::KeyReasonMissing => Ok(()),
        Err(Refusal::KeyTagMissing) if want == &Refusal::KeyTagMissing => Ok(()),
        Err(Refusal::KeyRoleMissing) if want == &Refusal::KeyRoleMissing => Ok(()),
        Err(Refusal::KeyEraseRoleAlone) if want == &Refusal::KeyEraseRoleAlone => Ok(()),
        Err(Refusal::KeyMetaTooLong) if want == &Refusal::KeyMetaTooLong => Ok(()),
        other => Err(Failure::unrefused(want, &other).within(what)),
    }
}

#[test]
fn correct_tags_and_roles_are_predefined_or_the_developers_own() -> Result<(), Failure> {
    for word in ["person", "agent", "background work", "service"] {
        let tag = Tag::parse(word)?;
        if tag.word() != word || tag.is_owned() {
            return Err(Failure::unequal("a predefined tag's word", &word, &tag.word()));
        }
    }
    let own = Tag::parse("scheduler")?;
    if own != Tag::Owned(String::from("scheduler")) || !own.is_owned() {
        return Err(Failure::missing("a developer's own tag", &own));
    }
    for (word, want) in [("read", Role::Read), ("write", Role::Write), ("read-write", Role::ReadWrite), ("deploy", Role::Deploy), ("admin", Role::Admin), ("erase", Role::Erase)] {
        let role = Role::parse(word)?;
        if role != want || role.word() != word {
            return Err(Failure::unequal("a predefined role's word", &want, &role));
        }
    }
    let own = Role::parse("auditor")?;
    if own != Role::Owned(String::from("auditor")) {
        return Err(Failure::missing("a developer's own role", &own));
    }
    Ok(())
}

#[test]
fn correct_a_key_has_a_name_a_reason_a_tag_and_a_role_and_each_missing_one_is_refused() -> Result<(), Failure> {
    let dev = id::issue();
    let meta = KeyMeta::new(dev, "deploy bot", "deploys the site", "service", "deploy")?;
    if meta.ordered_by() != dev || meta.name() != "deploy bot" || meta.reason() != "deploys the site" || meta.tag().word() != "service" || meta.role().word() != "deploy" {
        return Err(Failure::missing("the key's metadata", &meta));
    }
    refused(KeyMeta::new(dev, " ", "a reason", "service", "read"), &Refusal::KeyNameMissing, "a blank name")?;
    refused(KeyMeta::new(dev, "a name", "", "service", "read"), &Refusal::KeyReasonMissing, "a blank reason")?;
    refused(KeyMeta::new(dev, "a name", "a reason", " ", "read"), &Refusal::KeyTagMissing, "a blank tag")?;
    refused(KeyMeta::new(dev, "a name", "a reason", "service", ""), &Refusal::KeyRoleMissing, "a blank role")?;
    refused(KeyMeta::new(dev, "a name", "a reason", "service", "erase"), &Refusal::KeyEraseRoleAlone, "the erase role alone")?;
    Ok(())
}

#[test]
fn enforced_one_key_never_signs_for_two_agents_and_a_named_key_row_keeps_its_metadata() -> Result<(), Failure> {
    let (wall, origin, agent, other) = (id::issue(), id::issue(), id::issue(), id::issue());
    let signing = key(origin, agent)?;
    let meta = KeyMeta::new(id::issue(), "reader", "reads the wall", "person", "read")?;
    let row = KeyRow::named(wall, id::issue(), signing.public(), 10, meta.clone());
    let ends: [KeyEndRow; 0] = [];
    let held = KeySet::of(wall, std::slice::from_ref(&row), &ends)?;
    let back = held.named(signing.id())?;
    if back.meta() != Some(&meta) {
        return Err(Failure::missing("the key's metadata read back from its row", &back.meta()));
    }
    // The same public bytes begun for another agent are refused; for the same agent they are not a collision between agents.
    let second = key(origin, other)?.public();
    if !held.holds_public_for_another(&second) {
        return Err(Failure::missing("the same public bytes held for another agent", &second));
    }
    let same = key(origin, agent)?.public();
    if held.holds_public_for_another(&same) {
        return Err(Failure::missing("the same public bytes for the same agent", &same));
    }
    let old = KeyRow::new(wall, id::issue(), signing.public(), 12)?;
    if old.meta().is_some() {
        return Err(Failure::missing("no metadata for a key begun before keys carried metadata", &old.meta()));
    }
    Ok(())
}
