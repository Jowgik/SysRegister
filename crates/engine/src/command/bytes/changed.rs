//! The stored number of what a change names.

use crate::command::changing::Changed;
use crate::recorded::fault::Fault;

// The case number a stored command and its hash write for what a change names: one table, read back by `from_number`.
base::numbered!(data Changed, number, ChangedCase, Fault::CaseUnknown | SentCaseUnknown, Changed::Unit(_) = 1 as Unit, Changed::Node(_) = 2 as Node);
