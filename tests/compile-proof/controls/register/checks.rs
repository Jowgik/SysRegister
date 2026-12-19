// Fixture checks for the register's controls: two checks declared, two named only in comments, one only in a string.
fn path_amount_not_zero(amount: i64) -> bool {
    amount != 0
}

fn path_balances(sum: i64) -> bool {
    sum == 0
}

// fn path_commented_out is not declared: a comment is never a check.
/* fn path_also_commented() -> bool { true } */
const NAMED: &str = "fn path_only_in_a_string";
