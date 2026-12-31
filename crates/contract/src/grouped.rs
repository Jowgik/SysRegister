//! A whole number as a published text writes it.

/// `count` as the texts write it, its digits in threes: 2,000.
#[must_use]
pub fn grouped(count: usize) -> String {
    let digits: Vec<char> = count.to_string().chars().rev().collect();
    let threes: Vec<String> = digits.chunks(3).map(|three| three.iter().collect()).collect();
    threes.join(",").chars().rev().collect()
}
