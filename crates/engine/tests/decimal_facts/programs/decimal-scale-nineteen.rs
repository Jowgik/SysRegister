// expect: E0599 no variant
// A scale is a closed case of 0 to 18 digits: there is no case for 19, so a decimal past i64's digits cannot be named.
pub fn wrong() -> base::decimal::Scale { base::decimal::Scale::S19 }
