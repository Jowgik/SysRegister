// Planted indirections (zero-cost abstractions): each must be caught at its line. Never compiled; read as text only.
fn a(x: &dyn Fn()) {}
fn b() -> Box<u8> { Box::new(1) }
fn c() { Box::new(2); }
fn d(x: Rc<u8>) {}
fn e(x: Arc<u8>) {}
fn f() { Rc::new(1) }
fn g() { Arc::new(1) }
fn h(v: Vec<u8>) { v.leak() }
fn i() { let _x = String::new(); let _y: Box<u8>; }
// Allowed beside them: dyn in a line comment, Box<u8> in a line comment, Rc::new in a doc comment.
/// A doc comment names `dyn Trait`, Box<u8> and Arc::new.
/* A block comment names dyn Trait, Rc<u8>
   and Box::new across lines. */
fn j(boxed: u8, dynamic: u8, cow: Cow<str>) -> u8 { boxed + dynamic }
fn k(x: &dyn Fn()) { let _s = "// not a comment"; }
fn l() { let _t = "a /* not a comment */ Boxed"; }
