//! Reads the names of the measures a kind holds value in.

use crate::definitions::kind_file::KindFile;

impl KindFile {
    /// The names of the measures the kind holds value in, in the order the file writes them.
    pub(crate) fn measure_names(&self) -> impl Iterator<Item = &str> {
        self.value.iter().flat_map(|value| value.measures.iter().map(String::as_str))
    }
}
