//! Check 6, the product's own suite.

use crate::Front;

impl Front {
    /// Check 6, the product's own suite's exit status (ADR 0005 section 7), as the request names it: the developer's command runs
    /// the suite against this sandbox and sends its exit status. Status 0 passes and any other fails; a request that names none
    /// (a contract 18 body) fails as not measured.
    pub(super) fn suite_measured(suite_exit: Option<i64>) -> (bool, String) {
        match suite_exit {
            Some(0) => (true, String::from("The request names the product suite's exit status 0.")),
            Some(status) => (false, format!("The request names the product suite's exit status {status}, where 0 passes.")),
            None => (false, String::from("Not measured: the request names no product suite exit status.")),
        }
    }
}
