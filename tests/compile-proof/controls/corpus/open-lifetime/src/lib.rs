// Seeded defect: types that borrow, every field made public: a braced struct and a tuple struct, each with a lifetime. The
// corpus programs that build them must compile, and the check refuse.
#[derive(Debug)]
pub struct View<'a> {
    pub text: &'a str,
}

#[derive(Debug)]
pub struct Lent<'a, T>(pub &'a T);
