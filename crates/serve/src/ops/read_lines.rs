//! The reading of a service file's lines.

use contract::service::{LineFault, Refusal as ServiceRefusal};
use std::path::Path;

/// Every line of the service file `name` of the folder `dir`, none when the file is absent; a file that cannot be read, or a line that
/// is not `T`, is refused with its own cause.
pub(super) fn read_lines<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Result<Vec<T>, ServiceRefusal> {
    let text = match std::fs::read_to_string(dir.join(name)) {
        Ok(text) => text,
        Err(failed) if failed.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(failed) => return Err(ServiceRefusal::FileUnread(failed.kind())),
    };
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let row: T = serde_json::from_str(line).map_err(|unread| ServiceRefusal::LineUnread(LineFault::new(index.saturating_add(1), unread.classify())))?;
        rows.push(row);
    }
    Ok(rows)
}
