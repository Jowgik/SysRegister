//! The predefined roles and tags a key is made with, as the console's new-key form offers them, made from the engine's one listing of
//! each (`trigger::key::Role`, `trigger::key::Tag`), and the operations each role permits, asked of the engine's one mapping
//! (`engine::grant::role_permits`): the text of the console's file, which the program `sdk-codes` (`src/bin/sdk_codes.rs`) writes and
//! `tests/golden/tests/key_words.rs` holds the committed file to. No console file writes one of these words by hand.

use crate::sdk_words::lines;
use engine::grant::{operations, role_permits};
use trigger::key::{Role, Tag};

/// The console's lists, from the repository's root.
pub const CONSOLE: &str = "console/src/key-words.ts";

/// The text of the console's file. The erase role is left out: no key is made for it alone (design.md section 8), and the engine
/// refuses such a key.
#[must_use]
pub fn console() -> String {
    let roles: Vec<Role> = Role::each().filter(|role| !role.is_erase_alone()).collect();
    let tags: Vec<Tag> = Tag::each().collect();
    let roles = lines(&roles, |role| format!("  {{ word: \"{}\", operations: [{}] }},\n", role.word(), permitted(role)));
    let tags = lines(&tags, |tag| format!("  \"{}\",\n", tag.word()));
    format!(
        "// Made by crates/contract/src/key_words.rs from the enums `Role` and `Tag` of crates/trigger/src/key: never edited by hand.\n\
         // Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.\n\
         \n\
         /** The predefined roles a key may be made with, each with the operations it permits. */\n\
         export const KEY_ROLES = [\n{roles}] as const;\n\
         \n\
         /** The predefined tags of a key's actor. */\n\
         export const KEY_TAGS = [\n{tags}] as const;\n"
    )
}

/// The names of the operations `role` permits, quoted, in the order of their numbers.
fn permitted(role: &Role) -> String {
    operations().filter(|operation| role_permits(role, operation)).map(|operation| format!("\"{operation:?}\"")).collect::<Vec<_>>().join(", ")
}
