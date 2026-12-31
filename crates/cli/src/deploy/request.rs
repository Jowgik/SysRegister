//! What a deploy is asked.

use crate::http::Front;
use contract::place::Place;
use serve::deploy::Target;
use std::path::Path;

/// What a deploy is asked: the definitions file, the environment, the front with what its walls are reached under, and where the key signs
/// on the project and on the wall moved.
#[derive(Debug)]
pub struct Request<'a> {
    pub(super) definitions: &'a Path,
    pub(super) to: Target,
    pub(super) front: &'a Front,
    pub(super) project: &'a Place,
    pub(super) wall: &'a Place,
}

impl<'a> Request<'a> {
    /// What a deploy is asked: the definitions file's path, the environment, the front, the key's place on the project wall and its place
    /// on the wall the file is moved to.
    #[must_use]
    pub const fn of(definitions: &'a Path, to: Target, front: &'a Front, project: &'a Place, wall: &'a Place) -> Self {
        Self { definitions, to, front, project, wall }
    }
}
