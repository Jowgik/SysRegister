//! The engine's bars (core-rules.md, the fourteen bars), each check named by its bar. One test binary, so the shared helpers
//! of `common` are used by some check and no check is left out of a build. Every check runs against a Postgres 17.11 that
//! `DATABASE_URL` names; each makes a database of its own on it. Compile proof (bar 11) is `tests/compile-proof`, which
//! reads this crate's types; compatibility (bar 12) is N/A before the first release (core-rules.md, bar 12); mutants (bar
//! 13) are not run until he allows it (founder-rulings.md#the-test).

mod atomic;
mod attempts;
mod ceiling;
mod act;
mod act_size;
mod agent_grants;
mod grants_given;
mod audited;
mod common;
mod concurrent;
mod connected;
mod correct;
mod declared;
mod deterministic;
mod facts_of_acts;
mod held;
mod enforced_store;
mod immutable;
mod individual_wall;
mod isolated;
mod links;
mod load;
mod schema;
mod sealed;
mod sealer;
mod nothing;
mod one_connection;
mod repeats;
mod row_security;
mod keys;
mod wall_keys;
mod wall_list;
mod reopen;
mod read_keys;
mod kind_rules;
mod kinds;
mod ssot;
mod unique_values;
mod wide;
mod writer;
mod speed_plain;
mod act_cost;
