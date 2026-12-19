//! The last block of a wall's chain.

/// The last block of a wall's chain: none yet, or its number and head. Absence is a case, never a number 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Last {
    /// The wall has no block: the next is the first.
    Nothing,
    /// The wall's last block.
    Sealed {
        /// Its number in the wall.
        sequence: i64,
        /// Its head.
        head: [u8; 32],
    },
}
