// Must not compile: Scale is a closed enum of 0 to 18, so there is no case for 19 (E0599).
fn main() {
    let _scale = base::decimal::Scale::S19;
}
