//! Reads a key file from disk.

use crate::key_file::held_key::KeyFile;
use crate::key_file::key_text::KeyText;
use crate::key_file::refusal::Refusal;
use base::id;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use std::collections::BTreeMap;
use std::path::Path;
use zeroize::Zeroizing;

impl KeyFile {
    /// The key file at `file`, its text parsed once.
    ///
    /// # Errors
    /// `Unread` when it cannot be read; `NotAKeyFile` when its text is not a key file's; `KeyNotBase64` when a key it holds is not
    /// base64; the abstract unit's refusal of an id it holds.
    pub fn read(file: &Path) -> Result<Self, Refusal> {
        let text = Zeroizing::new(std::fs::read_to_string(file).map_err(|unread| Refusal::Unread(unread.kind()))?);
        let held: KeyText = serde_json::from_str(&text).map_err(|not_a_key_file| Refusal::NotAKeyFile(not_a_key_file.classify()))?;
        let decoded = |text: &str| STANDARD.decode(text).map_err(|_names_a_key_byte| Refusal::KeyNotBase64);
        let mut walls = BTreeMap::new();
        for (wall, placed) in &held.walls {
            let wall = id::parse(wall).map_err(Refusal::refused)?;
            let _first = walls.insert(wall, placed.parsed(wall)?);
        }
        Ok(Self {
            secret: Zeroizing::new(decoded(&held.secret)?),
            public: decoded(&held.public)?,
            origin: id::parse(&held.origin).map_err(Refusal::refused)?,
            id: id::parse(&held.id).map_err(Refusal::refused)?,
            walls,
        })
    }
}
