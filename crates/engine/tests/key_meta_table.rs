//! A named key's metadata lives in its own stored, tagged table; its cells carry the key, ordered-by, name, reason, tag and role, and
//! changing metadata changes the row tag. No assert macro (clippy.toml).

use base::id::{self, Uuid};
use engine::key_meta::KeyMetaRow;
use store::stored::{Stored, Tagged};
use support::failure::Failure;
use trigger::key::KeyMeta;

#[test]
fn enforced_a_key_metadata_row_stores_seven_columns_and_its_tag_covers_the_metadata() -> Result<(), Failure> {
    let (wall, key, dev): (Uuid, Uuid, Uuid) = (id::issue(), id::issue(), id::issue());
    let one = KeyMetaRow::new(wall, key, KeyMeta::new(dev, "reader", "reads the wall", "person", "read")?);
    let two = KeyMetaRow::new(wall, key, KeyMeta::new(dev, "writer", "writes the wall", "person", "write")?);
    let columns = <KeyMetaRow as Stored>::columns();
    if columns.len() != 7 {
        return Err(Failure::missing("seven metadata columns", &columns.len()));
    }
    if one.cells()?.len() != 7 || two.cells()?.len() != 7 {
        return Err(Failure::missing("seven metadata cells", &(one.cells()?.len(), two.cells()?.len())));
    }
    if one.tag_leaf()? == two.tag_leaf()? {
        return Err(Failure::missing("different tag leaves for different metadata", &one.tag_leaf()));
    }
    Ok(())
}
