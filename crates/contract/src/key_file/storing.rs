//! Writes a key file to disk.

use crate::key_file::held_key::KeyFile;
use crate::key_file::key_text::KeyText;
use crate::key_file::placed::Placed;
use crate::key_file::refusal::Refusal;
use crate::key_file::writing::Writing;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use std::io::Write as _;
use std::path::Path;
use zeroize::Zeroizing;

impl KeyFile {
    /// The key written to `file`, with mode 0600 when it is made.
    ///
    /// # Errors
    /// `Unmade` when the text cannot be made; `Unwritten` when the file cannot be opened (a new one over a file that exists) or written.
    pub fn write(&self, file: &Path, writing: Writing) -> Result<(), Refusal> {
        let held = KeyText {
            secret: STANDARD.encode(&*self.secret),
            public: STANDARD.encode(&self.public),
            origin: self.origin.to_string(),
            id: self.id.to_string(),
            walls: self.walls.iter().map(|(wall, place)| (wall.to_string(), Placed::of(place))).collect(),
        };
        let text = Zeroizing::new(serde_json::to_string(&held).map_err(|unmade| Refusal::Unmade(unmade.classify()))?);
        let mut opened = writing.options().open(file).map_err(|unopened| Refusal::Unwritten(unopened.kind()))?;
        opened.write_all(text.as_bytes()).map_err(|unwritten| Refusal::Unwritten(unwritten.kind()))
    }
}
