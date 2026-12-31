//! What a key's agent may do: a predefined role the developer may extend.

use super::predefined::predefined;

predefined! {
    /// The role a secret key's agent holds (founder, 2026-12-29: "the predefined roles be read, write, read-write, deploy, admin
    /// and erase, with developers able to add their own"; "erase is a predefined role. we shouldn't give a key for it. any key
    /// that has read-write can do erase."). A predefined role names the operations its agent may call; a developer's own role is
    /// recorded by the key's begin act and its agent's grants name what it may call.
    pub enum Role missing KeyRoleMissing {
        /// Read only (Read).
        Read = "read",
        /// Write only (Start, State, Retract, Join, Leave, Move).
        Write = "write",
        /// Read and write and erase (both, and Erase).
        ReadWrite = "read-write",
        /// Deploy only (Declare, End).
        Deploy = "deploy",
        /// Administer keys and grants (`BeginKey`, `EndKey`, `Grant`, never more than its holder holds).
        Admin = "admin",
        /// Erase only. Predefined but refused for a key alone: a read-write key holds it.
        Erase = "erase",
    }
}

impl Role {
    /// Whether the role is the erase role alone, which no key may be made for.
    #[must_use]
    pub const fn is_erase_alone(&self) -> bool {
        matches!(self, Self::Erase)
    }
}
