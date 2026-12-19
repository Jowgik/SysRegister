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
    /// `Unread` when it cannot be read or is not a key file; the abstract unit's refusal of an id it holds.
    pub fn read(file: &Path) -> Result<Self, Refusal> {
        let text = Zeroizing::new(std::fs::read_to_string(file).map_err(|_unread| Refusal::Unread)?);
        let held: KeyText = serde_json::from_str(&text).map_err(|_not_a_key_file| Refusal::Unread)?;
        let decoded = |text: &str| STANDARD.decode(text).map_err(|_not_base64| Refusal::Unread);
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
