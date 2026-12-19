// Seeded defect: a pub type in a private module. No program outside can name it, so the corpus cannot prove it sealed.
mod hidden {
    #[derive(Debug)]
    pub struct Amount(i64);

    impl Amount {
        pub fn minor_units(&self) -> i64 {
            self.0
        }
    }
}

pub fn units(amount: &hidden::Amount) -> i64 {
    amount.minor_units()
}
