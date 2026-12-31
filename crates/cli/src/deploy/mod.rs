//! The commands that drive a front (ADR 0005 section 5; founder, 2026-11-27: "put an agent and build it. portal will need it."; ADR 0021):
//! a deploy, a definitions file moved to a project's sandbox or production wall, and `found-under`, a wall's founding under a project.
//! The front holds no developer's secret, so each act is signed here, by a developer's secret key or an operator's key file: a deploy calls
//! the front's one deploy route with the file's text and the acts signed so far, signs the steps the answer asks for
//! (`DeployAnswer::signed`, the one place a step becomes an act) and calls again, until nothing is left to sign. A move waits for the
//! sealer to sign the project's declaring act: the command then prints `done: false` with the kinds it waits for, and is run again to
//! finish (the plan is read from the records each call).

mod by_secret;
mod deploying;
mod founding_under;
pub mod request;

pub(crate) use by_secret::by_secret;
pub(crate) use deploying::deploy;
pub(crate) use founding_under::found_under;
pub use request::Request;
