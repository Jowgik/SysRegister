//! A key row keeps its original seven stored columns and its tag is made over those seven columns only: key metadata is not in the
//! stored key row, so a pre-existing key row verifies its old tag and a named row has the same stored tag as an unnamed row with the
//! same identity. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use store::stored::{Stored, Tagged};
use store::trigger::key::KeyColumn;
use support::failure::Failure;
use trigger::key::{KeyMeta, KeyNamed, KeyRow, OriginKey};

fn signing(origin: Uuid, agent: Uuid) -> Result<OriginKey, Failure> {
    Ok(OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[9; 32])?)
}

#[test]
fn enforced_a_named_key_row_stores_seven_columns_and_its_tag_is_the_same_as_the_unnamed_row() -> Result<(), Failure> {
    let (wall, origin, agent, tx) = (id::issue(), id::issue(), id::issue(), id::issue());
    let key = signing(origin, agent)?;
    let meta = KeyMeta::new(id::issue(), "reader", "reads the wall", "person", "read")?;
    let named = KeyRow::named(wall, tx, key.public(), 10, meta);
    let plain = KeyRow::new(wall, tx, key.public(), 10)?;
    let want_columns = vec![
        KeyColumn::Wall,
        KeyColumn::Origin,
        KeyColumn::Id,
        KeyColumn::Agent,
        KeyColumn::Public,
        KeyColumn::Start,
        KeyColumn::Tx,
    ];
    if <KeyRow as Stored>::columns() != want_columns {
        return Err(Failure::missing("the seven original key row columns", &<KeyRow as Stored>::columns()));
    }
    let named_cells = named.cells()?;
    let plain_cells = plain.cells()?;
    if named_cells.len() != want_columns.len() || plain_cells.len() != want_columns.len() {
        return Err(Failure::missing("seven stored cells for both rows", &(named_cells.len(), plain_cells.len())));
    }
    if named.tag_leaf()? != plain.tag_leaf()? {
        return Err(Failure::missing("the same tag leaf for named and unnamed rows", &named.tag_leaf()));
    }
    Ok(())
}
