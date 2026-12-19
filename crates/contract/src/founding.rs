//! A wall's founding act as the front's platform wall and the `jowgik` command make it (design.md 4.5): the Agent kind it declares
//! for its first agent, its first agent's start, the declarations it carries, and every operation granted to that agent. One
//! owner, so the platform's operator and a developer's first agent are founded alike.

pub mod agent_kind;
mod commanding;
pub mod founder;
pub mod placing;

pub use agent_kind::AGENT;
pub use founder::Founder;
pub use placing::Placing;
