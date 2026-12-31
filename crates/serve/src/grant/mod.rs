//! Who a signed read is of, once its proof holds (ADR 0005 section 5). A wall's own keys prove every read. Jowgik's superusers read a
//! product wall through the portal: the portal's proof is proven on the platform wall, and the wall's platform administration agent,
//! which the platform wall keeps and the wall's own rows key, signs the read there (ADR 0017; founder, 2026-12-21: "then C"). No key
//! row is made in memory, and the writer, which proves every act against the wall's own keys, refuses an act the portal's key signs.

mod proving;
mod reaching;
pub mod reader;
pub mod signing;
mod whole;

pub use reader::Reader;
