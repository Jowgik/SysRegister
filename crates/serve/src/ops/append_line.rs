//! The appending of a line to a service file.

use contract::service::Refusal as ServiceRefusal;
use std::path::Path;

/// One line appended to the service file `name` of the folder `dir`, the folder made when it is absent. Each step that fails is
/// refused with its own cause and the error it met (`service::Refusal`), so no step's error is dropped.
pub(super) fn append_line<T: serde::Serialize>(dir: &Path, name: &str, line: &T) -> Result<(), ServiceRefusal> {
    use std::io::Write as _;
    let mut text = serde_json::to_string(line).map_err(|unmade| ServiceRefusal::LineUnmade(unmade.classify()))?;
    text.push('\n');
    std::fs::create_dir_all(dir).map_err(|failed| ServiceRefusal::FolderUnmade(failed.kind()))?;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(name)).map_err(|failed| ServiceRefusal::FileUnopened(failed.kind()))?;
    file.write_all(text.as_bytes()).map_err(|failed| ServiceRefusal::FileUnwritten(failed.kind()))
}
