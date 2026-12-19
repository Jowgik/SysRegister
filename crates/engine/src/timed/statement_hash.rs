//! A kind statement as fields of its command's hash.

use crate::timed::statement::KindStatement;
use base::leaf::Field;
use unit::shelf::Body as KindBody;

impl KindStatement {

    /// The statement as fields of its command's hash: the name, then the body in its one encoding.
    pub(crate) fn fields(&self) -> Vec<Field<'_>> {
        let mut encoded = Vec::new();
        KindBody::put(&self.body, &mut encoded);
        vec![Field::Text(self.name.as_str().into()), Field::Bytes(encoded.into())]
    }
}
