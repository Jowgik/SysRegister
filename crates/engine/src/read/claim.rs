//! Where a leaf offered for proof was sealed.

/// What a caller says of the leaf it offers for proof: the number of the block that sealed it, the table it was sealed in, and
/// the proof of its place among the leaves that block wrote there. The block is checked by the proof, which must reach the root
/// that block holds for the table (`Block::proves`), so a wrong number is refused and never believed.
#[derive(Debug, Clone)]
pub struct Claim<'a> {
    pub(super) sealing: i64,
    pub(super) table: seal::table::Table,
    pub(super) proof: &'a seal::tree::Proof,
}

impl<'a> Claim<'a> {
    /// The leaf was sealed by the block numbered `sealing`, in `table`, and `proof` is its place there.
    #[must_use]
    pub const fn of(sealing: i64, table: seal::table::Table, proof: &'a seal::tree::Proof) -> Self {
        Self { sealing, table, proof }
    }
}
