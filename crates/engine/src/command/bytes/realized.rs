//! The stored number of whether a part names its kind.

use crate::command::realized::Realized;
use crate::recorded::fault::Fault;

// The case number a stored command writes before a kind it may name (the trigger's, the transaction's) or a call it may make:
// one table, read back by `from_number`.
base::numbered!(data Realized<T>, number, RealizedCase, Fault::CaseUnknown | SentCaseUnknown, Realized::Generic = 1 as Generic, Realized::Kind(_) = 2 as Kind);
