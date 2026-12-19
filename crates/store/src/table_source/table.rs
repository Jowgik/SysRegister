//! One table as its marker states it.

use crate::table_source::create::Create;

/// One table as its marker states it, with the create step the marker gives it when it gives one.
#[derive(Debug)]
pub struct Table {
    pub(super) ident: String,
    pub(super) number: i64,
    pub(super) doc: String,
    pub(super) create: Option<Create>,
}
