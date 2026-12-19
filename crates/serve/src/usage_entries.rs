//! The front's entries in its product's usage ledger.

use crate::clock::now_micros;
use crate::front::Front;
use crate::{ops, telemetry};
use hyper::StatusCode;

impl Front {
    /// Whether the front counts the request as a read, an act or neither, per its route, and appends its request-ledger entry
    /// once its reply is decided. A ledger append that fails is written to the error stream and the reply stands: the
    /// engine's outcome is never changed by a counter.
    pub(crate) fn counted_usage(&self, counted: ops::Counted) {
        match counted {
            ops::Counted::None => {}
            ops::Counted::Reads => self.record_usage(contract::usage::Source::RequestLedger, contract::usage::Entry::Reads(1)),
            ops::Counted::Acts => self.record_usage(contract::usage::Source::RequestLedger, contract::usage::Entry::Acts(1)),
        }
    }

    /// One usage ledger entry for the product's folder, when one is set: `SREG_PRODUCT_DIR/usage`. A failed append is named
    /// on the error stream and never panics or changes a reply.
    fn record_usage(&self, source: contract::usage::Source, entry: contract::usage::Entry) {
        let Some(dir) = &self.product_dir else { return };
        let at = match now_micros() {
            Ok(at) => at,
            Err(refused) => {
                eprintln!("usage ledger: the clock refused: {refused:?}");
                return;
            }
        };
        if let Err(failed) = contract::usage::Ledger::at(dir.join("usage")).record(at, source, entry) {
            eprintln!("usage ledger: the entry was not appended: {failed}");
        }
    }

    /// The request `seen`, answered `status`, counted in the product's usage ledger when a proven key made it within its limit: what its
    /// requests a day are folded from (ADR 0008). A request no key proved and one over its key's limit add no line, so nobody grows the
    /// ledger past the limit of a key they hold; the telemetry counts both.
    pub(crate) fn count_answered(&self, seen: &telemetry::Seen, status: StatusCode) {
        if seen.within_limit() {
            self.record_usage(contract::usage::Source::AnswerLedger, contract::usage::Entry::Answered(status.as_u16()));
        }
    }

    /// The applied transaction counted as one write in the product's usage ledger, when a product folder is set; the act's
    /// own outcome is already the engine's and a failed counter never changes it.
    pub(crate) fn count_write(&self) {
        self.record_usage(contract::usage::Source::TransactionLedger, contract::usage::Entry::Writes(1));
    }
}
