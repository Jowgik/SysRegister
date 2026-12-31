//! The key metadata table's wall column is named `wall_id`, the name its stored query uses, never the shared wall name of reached
//! tables. No assert macro (clippy.toml).

use engine::key_meta::KeyMetaColumn;
use sea_query::Iden;
use support::failure::Failure;

#[test]
fn enforced_the_key_metadata_wall_column_is_named_wall_id() -> Result<(), Failure> {
    if KeyMetaColumn::Wall.unquoted() != "wall_id" {
        return Err(Failure::missing("the metadata wall column name", &KeyMetaColumn::Wall.unquoted()));
    }
    Ok(())
}
