// One target directory for every generated program (ADR 0004, defect row 22): every engine crate the corpus builds writes
// into this one directory, so the dependency closure is compiled once, and a lock on the directory makes a second harness
// run wait rather than build beside the first. The directory is the harness's own, under `target/compile-proof`.
use crate::refusal::Refusal;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::Path;

/// The one target directory every generated program's crate is built into.
pub(crate) const TARGET: &str = "target/compile-proof/shared";
const LOCK: &str = "target/compile-proof/shared.lock";

fn open(root: &Path) -> Result<File, Refusal> {
    let path = root.join(LOCK);
    let shown = path.display().to_string();
    if let Some(folder) = path.parent() {
        let shown = folder.display().to_string();
        fs::create_dir_all(folder).map_err(|error| Refusal::io(&shown, &error))?;
    }
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|error| Refusal::io(&shown, &error))
}

/// Waits for the run that holds the shared target directory, then holds it. The returned file is the hold: dropping it
/// releases the directory to the next run.
pub(crate) fn acquire(root: &Path) -> Result<File, Refusal> {
    let file = open(root)?;
    file.lock().map_err(|error| Refusal::io(LOCK, &error))?;
    Ok(file)
}

/// Holds the shared target directory without waiting: the file when it is free, `None` when another run holds it.
pub(crate) fn try_acquire(root: &Path) -> Result<Option<File>, Refusal> {
    let file = open(root)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(Refusal::io(LOCK, &error)),
    }
}
