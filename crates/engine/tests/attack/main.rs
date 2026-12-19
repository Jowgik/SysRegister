//! The attack on what is merged (founder, 2026-11-13: "the target after building atoms is to break the design and find
//! faults"). Each test is one attack through one door a caller or an attacker with database access has, names the promise it
//! targets (design.md section 1 and section 7, E1 to E7; core-rules.md, the fourteen bars) and asserts the engine refuses or the
//! verifier names it. A test that shows the engine accepts a broken record is a fault: it stays failing, and its message says
//! what got through. The attacker is a superuser connection of the test (`tamper`); every command goes through the engine's
//! public typed path. One test binary, its own `common`, so no helper is left unused.

mod common;
mod scene;
mod tamper;
mod rows;
mod trust;
mod anchor;
mod roster;
mod commands;
mod replay;
mod origin;
mod race;
mod stored;
mod rebuilt;
mod removed;
mod revoked;
mod nodes;
mod net_code;
mod claims;
mod act;
mod changes;
mod stored_text;
mod record_unit;
mod heldout;
mod loops;
mod opening;
mod decided;
mod escalation;
mod retried;
