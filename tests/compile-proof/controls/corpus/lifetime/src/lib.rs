// Correct case: sealed types that borrow, each with a lifetime: an enum, a braced struct with two lifetimes, a tuple struct
// with a type parameter beside its lifetime. The generator writes their programs as for a type with none; the corpus must
// hold.
#[derive(Debug)]
pub enum Field<'a> {
    Text(&'a str),
    Bytes(&'a [u8]),
    Absent,
}

#[derive(Debug)]
pub struct View<'a, 'b> {
    text: &'a str,
    field: Field<'b>,
}

#[derive(Debug)]
pub struct Lent<'a, T>(&'a T);

impl<'a, 'b> View<'a, 'b> {
    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn field(&self) -> &Field<'b> {
        &self.field
    }
}

impl<'a, T> Lent<'a, T> {
    pub fn get(&self) -> &'a T {
        self.0
    }
}
