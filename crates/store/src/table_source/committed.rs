//! Finds a generated block in committed source.

/// The line that opens the generated block in `table.rs`.
pub const BEGIN: &str = "// BEGIN GENERATED TABLES";
/// The line that closes it.
pub const END: &str = "// END GENERATED TABLES";
/// The line that opens the generated create-step block in `crates/engine/src/schema.rs`.
pub const STEPS_BEGIN: &str = "// BEGIN GENERATED STEPS";
/// The line that closes it.
pub const STEPS_END: &str = "// END GENERATED STEPS";

/// The text between `BEGIN` and `END` in committed source, without either line.
///
/// # Errors
/// The source holds no `BEGIN` line, or no `END` after it.
pub fn committed(source: &str) -> Result<String, String> {
    between(source, BEGIN, END)
}

/// The text between `STEPS_BEGIN` and `STEPS_END` in committed source, without either line.
///
/// # Errors
/// The source holds no `STEPS_BEGIN` line, or no `STEPS_END` after it.
pub fn committed_steps(source: &str) -> Result<String, String> {
    between(source, STEPS_BEGIN, STEPS_END)
}

fn between(source: &str, begin: &str, end: &str) -> Result<String, String> {
    let (_before, rest) = source.split_once(begin).ok_or_else(|| format!("no {begin} line"))?;
    let (block, _after) = rest.split_once(end).ok_or_else(|| format!("no {end} line"))?;
    Ok(block.trim_matches('\n').to_owned() + "\n")
}
