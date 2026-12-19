//! Row tags (design.md E4): "Each row carries a keyed tag under a wall key held outside the database; the engine never uses a
//! row whose tag fails." The tag is an HMAC-SHA256 (RFC 2104) under the wall's key over the leaf of the row (`row_leaf`, the one
//! formula of `crate::leaf`, over the row's table, its columns and every value). The key is a `WallKey`: the secret is a private
//! field with no getter and no `Debug` that prints it, it is made only by the key service of the engine, and the record's
//! database never holds it. A row is tagged by the engine as it is written and checked as it is read; no unit holds a key.

pub mod row_leaf;
pub mod tag_refusal;
pub mod wall_key;

pub use row_leaf::row_leaf;
pub use tag_refusal::TagRefusal;
pub use wall_key::WallKey;
