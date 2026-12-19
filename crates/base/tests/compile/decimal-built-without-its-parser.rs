// Must not compile: a decimal's fields are private, so no decimal is made without its parser (E0451).
fn main() {
    let _made = base::decimal::Decimal { units: 1, scale: base::decimal::Scale::S0 };
}
