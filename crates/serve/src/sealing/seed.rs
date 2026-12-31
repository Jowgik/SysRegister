//! The reading of the sealer's seed.

use super::Own;
use super::halted::Halted;
use super::source::Source;
use std::io::Read as _;
use zeroize::Zeroizing;

impl Source {
    /// The seed, wiped when dropped.
    ///
    /// # Errors
    /// `Unreadable` when the source cannot be read; `NotASeed` when it does not hold 32 bytes.
    pub(super) fn seed(&self) -> Result<Zeroizing<[u8; 32]>, Halted> {
        let unreadable = |why| Halted::Unreadable(Own::Seed, why);
        let bytes = match self {
            Self::File(path) => Zeroizing::new(std::fs::read(path).map_err(unreadable)?),
            Self::Input => {
                let mut read = Zeroizing::new(Vec::with_capacity(64));
                let _count = std::io::stdin().lock().take(33).read_to_end(&mut read).map_err(unreadable)?;
                read
            }
        };
        Ok(Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).map_err(|_wrong| Halted::NotASeed(Own::Seed, bytes.len()))?))
    }
}
