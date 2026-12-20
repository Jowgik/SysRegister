//! The act path's bars (docs/design.md sections 3, 4.5, 6 and 8), each check named by its bar: the act node, the
//! membership row, the grant for the operation an act calls, decisions from memory and batches. One test binary with a common of
//! its own. Every check runs against a Postgres 17.11 that `DATABASE_URL` names; each makes a database of its own on it.

mod act_node;
mod batch;
mod common;
mod grants;
mod job;
mod memberships;
mod mixed;
mod node_facts;
mod reads;
mod split;
mod wall_root;
mod wide;
