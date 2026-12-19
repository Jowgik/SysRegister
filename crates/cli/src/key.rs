//! The key file as the `jowgik` command uses it: the front's one key file (`contract::key_file::KeyFile`, its one reader and
//! writer, its secret private and wiped on drop). The command's own operations on it are the `KeyFileCli` trait, implemented in
//! `key_file_cli.rs`; this module parses no text of the file and holds no second copy of it.

pub use contract::key_file::{KeyFile, Writing};
