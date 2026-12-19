//! Who a signed read is of, once its proof holds (ADR 0005 section 5). A wall's own keys prove its agents' reads. Jowgik's portal reads
//! each wall of a product under its own key (founder-rulings.md#identity-agent-permission, 2026-11-26, "supabase way."), and which walls
//! those are is what the platform wall's facts state: a product's project and live walls and its developers' sandbox walls. Nothing of
//! it is kept in memory, so a front started again answers the same, and nothing of it is written to a developer's wall, so the writer,
//! which proves every act against the wall's own keys, refuses an act the portal's key signs.

mod proving;
mod reaching;
pub mod reader;
mod whole;

pub use reader::Reader;
