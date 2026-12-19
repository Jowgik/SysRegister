// Seeded defect: a type declared inside a function body. No program can name it.
pub fn units() -> i64 {
    #[derive(Debug)]
    pub struct Local(i64);
    Local(1).0
}
