//! The wire form of every request (design.md 4.2: "the front checks the signature and parses"; core-rules.md bar 11: outside data
//! enters through one parser returning a `Result`). Each route has one parser, from the body's bytes to its typed request or a
//! refusal with its code. A command travels as the engine's own stored form of it (`engine::command::bytes`), base64 in JSON: the
//! bytes hold the whole command and its signed trigger, so the front adds no second encoding of a command.
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

pub mod act;
pub mod asked;
pub mod body;
pub mod command;
pub mod count;
mod declare;
pub mod encoding;
pub mod environment;
pub mod factor;
pub mod field;
pub mod founding;
pub mod founding_asked;
pub mod kind_read;
pub mod live;
pub mod member;
pub mod number_read;
pub mod platform_hash;
pub mod product;
pub mod proof;
pub mod read;
pub mod signup;
pub mod target;
pub mod wall_founding;

pub use act::Act;
pub use act::body::{ActBody, BodyActBody, CommandActBody};
pub use asked::Asked;
pub use body::json;
pub use command::command;
pub use count::counted;
pub use encoding::{base64, bytes};
pub use environment::Environment;
pub use environment::body::FoundationBody;
pub use factor::Factor;
pub use factor::body::FactorBody;
pub use factor::covering::Covered;
pub use factor::second::Second;
pub use field::Kind;
pub use founding::Founding;
pub use founding::key_body::KeyBody;
pub use founding_asked::FoundingAsked;
pub use founding_asked::body::FoundingBody;
pub use founding_asked::named::Named;
pub use kind_read::KindRead;
pub use live::Live;
pub use live::body::LiveBody;
pub use member::Member;
pub use member::body::MemberBody;
pub use number_read::NumberRead;
pub use platform_hash::request_hash;
pub use product::Product;
pub use product::body::ProductBody;
pub use product::founded::Founded;
pub use product::issue::Issue;
pub use product::walls::Walls;
pub use proof::{PROOF_HEADER, ProofBody};
pub use read::Read;
pub use read::body::ReadBody;
pub use signup::Signup;
pub use signup::body::{CarriedBody, Start};
pub use signup::ids::Ids;
pub use target::kind_query::KIND;
pub use target::organization_query::{ORGANIZATION, organization};
pub use target::path_id::path_id;
pub use target::path_number::path_number;
pub use target::unescaping::unescaped;
pub use wall_founding::WallFounding;
pub use wall_founding::body::WallBody;
pub use wall_founding::signing::Signing;
