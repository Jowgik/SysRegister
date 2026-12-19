// Planted stored lists and finders (ban 19): each must be caught at its line. Never compiled; read as tokens only.
pub const CASES: [u8; 3] = [1, 2, 3];
pub static NAMES: &[&str] = &["a", "b"];
const LOCAL: &'static [char] = &['x'];
static mut COUNTS: [i64; 2] = [0, 0];
macro_rules! listed {
    ($ty:ident, $($case:ident),+) => {
        impl $ty { pub const ALL: [Self; 2] = [$(Self::$case),+]; }
    };
}
fn finders(values: &[u8]) -> bool {
    values.iter().find(|value| **value == 1).is_some()
        && values.iter().position(|value| *value == 2).is_some()
        && values.iter().rposition(|value| *value == 3).is_some()
        && values.iter().find_map(|value| Some(*value)).is_some()
}
// Allowed beside them: a const fn, a const of one value, a const generic, an array of units, a field named find, a lifetime.
pub const fn leaf() -> [u8; 32] { [0; 32] }
pub const ONE: u8 = 1;
fn array<const N: usize>() -> [u8; N] { [0; N] }
const _WELL_FORMED: [(); 0] = [(); 0];
fn field(held: &Held) -> u8 { held.find }
fn lifetime(text: &'static str) -> &'static str { text }
