//! The answers of the front's read routes (ADR 0005 section 5, bar 12), each declared once in the contract's own macro
//! (`wire_types!`), so the contract shows the fields an answer has and the SDK reads them, and a reply is written from the type
//! the contract shows. Each answer is built from the engine's typed rows by its constructors here, never from SQL and never from
//! a copy of a row's value kept beside it.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod members;
mod members_shaping;
pub mod month_bounds;
pub mod monthly_active;
pub mod nodes;
mod nodes_shaping;
pub mod units;
mod units_shaping;
pub mod usage;
mod usage_shaping;
mod utc_parts;
pub mod utc_text;
pub mod versions;
mod versions_shaping;

pub use members::{ChangeAnswer, MemberAnswer, MembersAnswer};
pub use month_bounds::month_bounds;
pub use monthly_active::MONTHLY_ACTIVE_SOURCE;
pub use nodes::{NodeStandingAnswer, UnitNodesAnswer};
pub use units::{UnitAnswer, UnitsAnswer};
pub use usage::{UsageAnswer, UsageDayAnswer, UsageMeterAnswer, UsagePeriodAnswer, UsageTimeAnswer};
pub use utc_text::{month_start_text, utc_text};
pub use versions::{VersionAnswer, VersionFactAnswer, VersionsAnswer};
