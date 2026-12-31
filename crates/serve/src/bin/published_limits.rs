//! Writes the published limits the docs state from the constants the code obeys, run at the repository's root.

use serve::{LIMITS_FILE, limits_file};

fn main() -> Result<(), std::io::Error> {
    std::fs::write(LIMITS_FILE, limits_file())
}
