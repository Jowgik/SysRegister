//! The four tables whose rows the engine owns: the attempts, the commands, the repeats and the wall root's nodes. Their row
//! types live in `crates/engine` (`attempts`, `recorded`, `repeat`, `wall_path`); their table identities are declared here,
//! where the schema's list is read, because the store sits below the engine and cannot read its source. A table of the store's
//! own is declared beside its row type; these four are the exception the layer sets.

crate::schema!(Attempts = 24 => "attempts" => "The attempts table: how many attempts each refusal refused since the row before."; step Attempts = 50, Outside, Compatible, "attempts", || Statement::Create(Box::new(tagged(<AttemptRow>::table()))));
crate::schema!(Commands = 4 => "commands" => "The commands table: each command, stored whole with the act it made."; step Commands = 40, Record, Compatible, "commands", || Statement::Create(Box::new(tagged(<CommandRow>::table()))));
crate::schema!(Repeats = 17 => "repeats" => "The repeats table: each refusal that repeats the agent's last one, one row with its command whole (Decided 2026-11-14b, A and B)."; step Repeats = 41, Record, Compatible, "repeats", || Statement::Create(Box::new(tagged(<RepeatRow>::table()))));
crate::schema!(WallRootNodes = 28 => "wall_root_nodes" => "The wall root nodes table: the nodes of the wall root's tree each batch changed."; step WallRootNodes = 37, Record, Compatible, "wall root nodes", || Statement::Create(Box::new(tagged(<PathRow>::table()))));
// The seal's blocks table is held as `table::Unsealed`, not a `Table` of `table.rs`, so its create step is a `step!` marker
// without a table part; the engine's `BlockRow` names the row type the generated line builds.
crate::step!(Blocks = 9, Record, Compatible, "seal blocks", || Statement::Create(Box::new(tagged(<BlockRow>::table()))));
// The founded walls table is no `Table` either: no commit writes a leaf in it, and a `Table` adds its count and its root to the blocks
// table's own statement, a step already released.
crate::step!(FoundedWalls = 56, Listed, Compatible, "founded walls", || Statement::Create(Box::new(tagged(<FoundedRow>::table()))));
// The refusal units and refusal seals tables are no `Table` for the same released statement: the units are sealed in a log of their own,
// whose blocks are the seals. Each is compatible: no block, count, root or head of the wall changes, and an earlier build reads neither.
crate::step!(RefusalUnits = 58, Record, Compatible, "refusal units", || Statement::Create(Box::new(tagged(<RefusalUnitRow>::table()))));
crate::step!(RefusalSeals = 59, Record, Compatible, "refusal seals", || Statement::Create(Box::new(tagged(<RefusalSealRow>::table()))));
