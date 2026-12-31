//! The key metadata table's wall column is the shared `wall` name that tagged row reads select and hold to. No assert macro.

use engine::key_meta::KeyMetaColumn;
use sea_query::Iden;
use support::failure::Failure;

#[test]
fn enforced_the_key_metadata_wall_column_is_the_shared_wall_name() -> Result<(), Failure> {
    if KeyMetaColumn::Wall.unquoted() != "wall" {
        return Err(Failure::missing("the shared wall column name", &KeyMetaColumn::Wall.unquoted()));
    }
    Ok(())
}
