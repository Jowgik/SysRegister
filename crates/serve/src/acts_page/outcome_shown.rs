//! An act's outcome as the page shows it.

use base::mark::Read as Marked;
use base::words::Said;
use engine::cause::Cause;
use transaction::Header;
use transaction::outcome::Outcome;

/// An act as the page shows it: whether it was accepted, its code when refused, and the refusal's words and next step.
pub(super) fn shown_outcome(header: &Header<Cause, Marked>) -> (String, Option<String>, String, String) {
    match header.outcome() {
        Outcome::Applied => (String::from("accepted"), None, String::new(), String::new()),
        Outcome::Refused(cause) => {
            // The list's contract holds its words as text, empty when the unit that owns the code writes none.
            let (words, next) = match cause.words() {
                Said::Own(words) => (String::from(words.says()), String::from(words.next())),
                Said::Unsaid => (String::new(), String::new()),
            };
            (String::from("refused"), Some(String::from(cause.code())), words, next)
        }
    }
}
