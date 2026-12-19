//! What `deploy` is asked.

use base::id::Uuid;

/// What `deploy` is asked: the definitions file, the environment, the front, the project and the wall moved.
#[derive(Debug)]
pub struct Request<'a> {
    pub(super) definitions: &'a str,
    pub(super) to: &'a str,
    pub(super) front: &'a str,
    pub(super) project: Uuid,
    pub(super) wall: Uuid,
}

impl<'a> Request<'a> {
    /// What `deploy` is asked: the definitions file's path, the environment's word (sandbox or production), the front's address
    /// (`http://host:port`), the project wall and the wall the file is moved to.
    #[must_use]
    pub const fn of(definitions: &'a str, to: &'a str, front: &'a str, project: Uuid, wall: Uuid) -> Self {
        Self { definitions, to, front, project, wall }
    }
}
